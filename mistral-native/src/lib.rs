use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use discord_rpc_client::Client;
use discord_webhook_rs::{Embed, Field, Footer, Webhook};
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::{jint, jstring},
};
use rustmatica::Litematic;
use serde::{Deserialize, Serialize};

static CONFIG_CACHE: OnceLock<Mutex<ConfigContainer>> = OnceLock::new();
const CONFIG_URL: &str = env!("CONFIG_URL");

struct Schematic {
    name: String,
    author: String,
    pos: BlockPos,
    total_blocks: i64,
}

struct BlockPos {
    x: i32,
    y: i32,
    z: i32,
}

#[derive(Serialize)]
struct LogoutPayload {
    nickname: String,
    timestamp: u64,
}

#[derive(Serialize)]
struct LinkPayload {
    code: jint,
    uuid: String,
}

#[derive(Deserialize, Clone)]
pub struct RemoteConfig {
    screenshots_webhook: String,
    schematics_webhook: String,
    logout_url: String,
    link_url: String,
}

struct ConfigContainer {
    config: RemoteConfig,
    last_fetched: Instant,
}

impl LinkPayload {
    fn new(code: jint, uuid: String) -> Self {
        Self { code, uuid }
    }
}

impl BlockPos {
    fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

impl Schematic {
    fn new(name: String, author: String, pos: BlockPos, total_blocks: i64) -> Self {
        Self {
            name,
            author,
            pos,
            total_blocks,
        }
    }
}

impl LogoutPayload {
    pub fn new(nickname: String, timestamp: u64) -> Self {
        Self {
            nickname,
            timestamp,
        }
    }
}

fn parse_schematic(path: &Path) -> Result<(Schematic, Litematic, String), String> {
    let litematic: Litematic =
        Litematic::read_file(path).map_err(|e| format!("Ошибка чтения файла лайтматики: {e:?}"))?;

    let name = litematic.metadata.name.to_string();
    let author = litematic.metadata.author.to_string();

    let size = litematic.total_blocks();
    let pos = litematic.enclosing_size();

    let mut block_count: HashMap<String, usize> = HashMap::new();
    for rg in &litematic.regions {
        for block in rg.blocks() {
            if block.1.name == "minecraft:air" {
                continue;
            }

            *block_count.entry(block.1.name.to_string()).or_insert(0) += 1;
        }
    }

    let mut block_vec: Vec<(String, usize)> = block_count.into_iter().collect();
    block_vec.sort_by_key(|b| std::cmp::Reverse(b.1));

    block_vec.truncate(5);

    let top_5_ids: Vec<String> = block_vec
        .into_iter()
        .take(5)
        .map(|(id, _count)| id.strip_prefix("minecraft:").unwrap_or(&id).to_string())
        .collect();

    let schem = Schematic::new(
        name,
        author,
        BlockPos::new(pos.x.abs(), pos.y.abs(), pos.z.abs()),
        size,
    );

    Ok((schem, litematic, top_5_ids.join("\n")))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_k1llm3sixy_mistral_platform_NativeLib_send_1screenshot(
    mut env: JNIEnv,
    _class: JClass,
    file_path_j: JString,
    nickname_j: JString,
    position_j: JString,
    description_j: JString,
) -> jstring {
    let Ok(file_path_str) = env.get_string(&file_path_j).map(String::from) else {
        return env
            .new_string("JNI Error: Не удалось прочитать file_path")
            .unwrap()
            .into_raw();
    };
    let Ok(nickname_str) = env.get_string(&nickname_j).map(String::from) else {
        return env
            .new_string("JNI Error: Не удалось прочитать nickname")
            .unwrap()
            .into_raw();
    };
    let Ok(position_str) = env.get_string(&position_j).map(String::from) else {
        return env
            .new_string("JNI Error: Не удалось прочитать position")
            .unwrap()
            .into_raw();
    };
    let Ok(description_str) = env.get_string(&description_j).map(String::from) else {
        return env
            .new_string("JNI Error: Не удалось прочитать описание")
            .unwrap()
            .into_raw();
    };

    let file_path = Path::new(&file_path_str);
    if !file_path.exists() {
        return env
            .new_string(format!(
                "IO Error: Файл скриншота не существует: {file_path_str}"
            ))
            .unwrap()
            .into_raw();
    }

    let timestamp = Instant::now().elapsed().as_nanos();
    let temp_path = file_path.with_file_name(format!("upload{timestamp}.jpg"));
    if let Err(e) = std::fs::copy(file_path, &temp_path) {
        return env
            .new_string(format!("IO Error: Не удалось создать копию: {e}"))
            .unwrap()
            .into_raw();
    }

    let embed = Embed::new()
        .description(description_str)
        .footer(Footer::new().text(format!("{nickname_str} · {position_str}")))
        .image(format!("attachment://{}{}.jpg", "upload", timestamp));

    let webhook = Webhook::new(get_config().screenshots_webhook)
        .add_embed(embed)
        .content("")
        .add_file(temp_path.to_string_lossy());

    let result = webhook.send();

    if let Err(e) = fs::remove_file(&temp_path) {
        return env
            .new_string(format!(
                "IO Error: Не удалось удалить временную копию скриншота: {e}"
            ))
            .unwrap()
            .into_raw();
    }

    match result {
        Ok(_) => std::ptr::null_mut(),
        Err(e) => env
            .new_string(format!(
                "Webhook Error: Не удалось отправить скриншот: {:?}",
                e
            ))
            .unwrap()
            .into_raw(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_k1llm3sixy_mistral_platform_NativeLib_send_1schematic(
    mut env: JNIEnv,
    _class: JClass,
    file_path_j: JString,
    nickname_j: JString,
) -> jstring {
    let Ok(file_path_str) = env.get_string(&file_path_j).map(String::from) else {
        return env
            .new_string("JNI Error: Не удалось прочитать file_path")
            .unwrap()
            .into_raw();
    };
    let Ok(nickname_str) = env.get_string(&nickname_j).map(String::from) else {
        return env
            .new_string("JNI Error: Не удалось прочитать nickname")
            .unwrap()
            .into_raw();
    };

    let file_path = Path::new(&file_path_str);
    if !file_path.exists() {
        return env
            .new_string(format!(
                "IO Error: Файл схемы не существует: {file_path_str}"
            ))
            .unwrap()
            .into_raw();
    }

    let (schem, litematic, blocks) = match parse_schematic(file_path) {
        Ok(res) => res,
        Err(e) => return env.new_string(e).unwrap().into_raw(),
    };

    let mut embed = Embed::new()
        .add_field(
            Field::new()
                .name("🔹 Название:")
                .value(&schem.name)
                .inline(false),
        )
        .add_field(
            Field::new()
                .name("🔹 Автор:")
                .value(&schem.author)
                .inline(false),
        )
        .add_field(
            Field::new()
                .name("🔹 Размеры:")
                .value(format!("{}x{}x{}", schem.pos.x, schem.pos.y, schem.pos.z))
                .inline(false),
        )
        .add_field(
            Field::new()
                .name("🔹 Всего блоков:")
                .value(schem.total_blocks.to_string())
                .inline(false),
        )
        .add_field(
            Field::new()
                .name("🔹Топ 5 блоков:")
                .value(&blocks)
                .inline(false),
        )
        .footer(Footer::new().text(nickname_str));

    let mut webhook = Webhook::new(get_config().schematics_webhook)
        .content("")
        .add_file(file_path.to_string_lossy());

    let mut temp_path: Option<PathBuf> = None;

    if let Some(preview) = litematic.metadata.preview_image()
        && let Some(parent) = file_path.parent()
    {
        let timestamp = Instant::now().elapsed().as_nanos();

        let file_name = format!("mistral_temp_{timestamp}.png");
        let preview_path = parent.join(&file_name);
        let preview_str = preview_path.to_string_lossy().into_owned();

        if preview.save(&preview_str).is_ok() {
            webhook = webhook.add_file(preview_str);
            embed = embed.image(format!("attachment://{file_name}"));
            temp_path = Some(preview_path);
        }
    }

    webhook = webhook.add_embed(embed);
    let send_result = webhook.send();

    if let Some(path) = temp_path {
        let _ = fs::remove_file(path);
    };

    match send_result {
        Ok(_) => std::ptr::null_mut(),
        Err(e) => env
            .new_string(format!(
                "Webhook Error: Не удалось отправить схему: {:?}",
                e
            ))
            .unwrap()
            .into_raw(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_k1llm3sixy_mistral_platform_NativeLib_init_1rpc(
    _env: JNIEnv,
    _class: JClass,
) {
    thread::spawn(|| {
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::from_secs(0))
            .as_secs();

        loop {
            let mut drpc = Client::new(1516628208181841950);
            drpc.start();

            let res = drpc.set_activity(|a| {
                a.state("Играет в Minecraft")
                    .timestamps(|t| t.start(start_time))
            });

            if res.is_ok() {
                loop {
                    thread::sleep(Duration::from_secs(15));

                    if drpc
                        .set_activity(|a| {
                            a.state("Играет в Minecraft")
                                .timestamps(|t| t.start(start_time))
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }

            thread::sleep(Duration::from_secs(10));
        }
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_k1llm3sixy_mistral_platform_NativeLib_send_1disconnect(
    mut env: JNIEnv,
    _class: JClass,
    nickname_j: JString,
) -> jstring {
    let Ok(nickname_str) = env.get_string(&nickname_j).map(String::from) else {
        return env
            .new_string("JNI Error: не удалось прочитать nickname")
            .unwrap()
            .into_raw();
    };

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let logout_url = get_config().logout_url;

    let payload = LogoutPayload::new(nickname_str, timestamp);

    match ureq::post(&logout_url)
        .content_type("application/json")
        .send_json(&payload)
    {
        Ok(res) => {
            if res.status().as_u16() == 200 {
                std::ptr::null_mut()
            } else {
                env.new_string(format!("API Error: Сервер вернул код {}", res.status()))
                    .unwrap()
                    .into_raw()
            }
        }
        Err(e) => env
            .new_string(format!("Network Error: Сервер недоступен: {:?}", e))
            .unwrap()
            .into_raw(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_k1llm3sixy_mistral_platform_NativeLib_send_1link(
    mut env: JNIEnv,
    _class: JClass,
    code_j: jint,
    uuid_j: JString,
) -> jstring {
    let Ok(uuid_str) = env.get_string(&uuid_j).map(String::from) else {
        return env
            .new_string("JNI Error: не удалось прочитать UUID")
            .unwrap()
            .into_raw();
    };

    let link_url = get_config().link_url;

    let payload = LinkPayload::new(code_j, uuid_str);

    match ureq::post(&link_url)
        .content_type("application/json")
        .send_json(payload)
    {
        Ok(res) if res.status() == 200 => std::ptr::null_mut(),
        Ok(res) => env
            .new_string(format!("API Error: Код неверный (код {})", res.status()))
            .unwrap()
            .into_raw(),
        Err(e) => env
            .new_string(format!("Network Error: {}", e))
            .unwrap()
            .into_raw(),
    }
}

fn get_config() -> RemoteConfig {
    let container_mutex = CONFIG_CACHE.get_or_init(|| {
        Mutex::new(ConfigContainer {
            config: RemoteConfig {
                screenshots_webhook: "".to_string(),
                schematics_webhook: "".to_string(),
                logout_url: "".to_string(),
                link_url: "".to_string(),
            },
            last_fetched: Instant::now() - Duration::from_secs(100),
        })
    });

    let mut lock = container_mutex.lock().unwrap();

    if lock.last_fetched.elapsed() > Duration::from_secs(60) {
        let new_config = ureq::get(CONFIG_URL)
            .call()
            .map_err(|_| ())
            .and_then(|mut res| res.body_mut().read_to_string().map_err(|_| ()))
            .and_then(|body| serde_json::from_str::<RemoteConfig>(&body).map_err(|_| ()));

        if let Ok(cfg) = new_config {
            lock.config = cfg;
            lock.last_fetched = Instant::now();
        }
    }

    lock.config.clone()
}

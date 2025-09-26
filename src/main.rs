use std::time::Duration;

use rocket::response::stream::Event;
use rocket::response::stream::EventStream;
use rocket::serde::json::Json;
use rocket::{catch, catchers, get, routes};
use tracing::info;
use ztp_tokens::tokenize;

mod rest;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let routes = routes![root];

    tokio::spawn(async {
        rocket::build()
            .mount("/", routes)
            .register("/", catchers![not_found])
            .launch()
            .await
    });

    let _ = tokio::signal::ctrl_c().await;
    tokio::time::sleep(Duration::from_secs(1)).await;
}

#[catch(404)]
fn not_found() -> &'static str {
    "\n[SYSTEM_ERROR]: You are knocking on the wrong door. Or maybe... this door doesn't exist yet.\n"
}

const ROOT_MSG: &str = r#"
Привет. Похоже, адрес для ZetrProject попал в нужные руки.
Что ж, начнём.

++== [ДОБРО ПОЖАЛОВАТЬ В ZTP] ==++
Это игра, где придётся говорить с сервисами на их языке: HTTP, WebSocket, gRPC, GraphQL и не только. 
Всё — из терминала. Без установок подозрительных бинарников. Только открытые инструменты.

Если используется Windows — рекомендована WSL: https://learn.microsoft.com/ru-ru/windows/wsl/install
Сейчас доступна только русская версия. Английская локализация запланирована.
Игра — это микс: учебник, CTF и развлечение для тех, кто любит боль протоколов.
Оценка времени: от 4 часов (зависит от упорства и скриптов).

++== [НЕОБХОДИМЫЕ ИНСТРУМЕНТЫ] ==++
curl, wget, websocat, grpcurl, graphqurl, python, grep, sed, awk, jq
(список будет пополняться по мере прохождения)

++== [ПРИНЦИПЫ БЕЗОПАСНОСТИ] ==++
— Не требуется установка закрытых исполняемых файлов.
— Все используемые утилиты — с открытым исходным кодом.
— Исходники самой игры — доступны тут: /* TODO: вставить ссылку */

Можно написать скрипт, который пройдёт всё за тебя. 
Но научит ли это чему-нибудь? Выбор за тобой.

++== [БЫСТРЫЙ СТАРТ] ==++
Старт: curl https://zetrproject.xyz/begin

++== [НУЛЕВОЙ ШАГ: САМООЦЕНКА] ==++
Проверка окружения: 
  curl -s https://zetrproject.xyz/health | jq
Если видишь {"status":"ok"} — всё готово.

И помни: не доверяй никому. Даже этому сообщению.
"#;

#[get("/")]
async fn root() -> &'static str {
    ROOT_MSG
}

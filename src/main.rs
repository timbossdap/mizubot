use serenity::all::{Client, Context, EventHandler, GatewayIntents, Message, Ready};
struct Handler;
#[serenity::async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _ctx: Context, ready: Ready) {
        println!("Successfully logged in as {}!!", ready.user.name);
    }
    async fn message(&self, ctx: Context, msg: Message){
        if msg.author.bot {
            return;
        }
        if msg.content == "demoncat" {
            if let Err(e) = msg.channel_id.say(&ctx.http, "THE ONE AND ONLY! :3").await {
                eprintln!("Couldn't send the message :< {e}");
            }       
        }
        if msg.content == "$ping" {
            if let Err(e) = msg.channel_id.say(&ctx.http, "PONG!!").await {
                eprintln!("Couldn't send the message :< {e}");
            }
        }
        if let Some(arg) = msg.content.strip_prefix("$timer ") {
            let arg = arg.trim();
            let (duration_text, reminder) = match arg.split_once(' ') {
                Some((duration, rest)) => (duration, rest.trim()),
                None => (arg, ""),
            };
            let Some(seconds,) = parse_duration(duration_text) else {
                if let Err(e) = msg
                    .channel_id
                    .say(&ctx.http, "Usage: $timer 10s | 5m | 1h | smth smth")
                    .await
                {
                    eprintln!("Couldn't send the message :< {e}");
                }
                return;
            };
            let reminder_text = if reminder.is_empty() {
                "Timer".to_string()
            } else {
                reminder.to_string()
            };
            let channel_id = msg.channel_id;
            let http = ctx.http.clone();
            if let Err(e) = msg
                .channel_id
                .say(&ctx.http, format!("Timer set for uhhhh... {seconds} seconds!! Cause ur forgetfu- i mean {reminder_text} :p"))
                .await
            {
                eprintln!("Couldn't send the time message :< {e}");
            }
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
                if let Err(e) = channel_id
                    .say(&http, format!("Time's up!... I SAID TIME'S UP!!! reminder: {seconds}s for {reminder_text}"))
                    .await
                {
                    eprintln!("Couldn't send the timer message :< {e}");
                }
            });
        }
    }
}
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN not set");
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("failed to create client");
    if let Err(e) = client.start().await {
        eprintln!("Bot stopped with error :< {e}");
    }
}

fn parse_duration(text: &str) -> Option<u64> {
    if let Some(number) = text.strip_suffix('s') {
        number.parse::<u64>().ok()
    } else if let Some(number) = text.strip_suffix('m') {
        number.parse::<u64>().ok().map(|minutes| minutes * 60)
    } else if let Some(number) = text.strip_suffix('h') {
        number.parse::<u64>().ok().map(|hours| hours * 3600)
    } else {
        None
    }
}

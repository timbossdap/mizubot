use serenity::all::{
    Client, Command, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponse, CreateInteractionResponseMessage, EventHandler, GatewayIntents,
    InstallationContext, Interaction, InteractionContext, Mentionable, Message, Ready,
};
struct Handler;
#[serenity::async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("Successfully logged in as {}!!", ready.user.name);
        let timer = CreateCommand::new("timer")
            .description("set a timer for smth")
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::Integer,
                    "seconds",
                    "how many seconds (max 86400)",
                )
                .required(true)
                .min_int_value(1)
                .max_int_value(86_400),
            )
            .add_option(CreateCommandOption::new(
                CommandOptionType::String,
                "note",
                "what is dis timer for",
            ))
            .integration_types(vec![InstallationContext::Guild, InstallationContext::User])
            .contexts(vec![
                InteractionContext::Guild,
                InteractionContext::BotDm,
                InteractionContext::PrivateChannel,

            ]);
        if let Err(e) = Command::set_global_commands(&ctx.http, vec![timer]).await {
            eprintln!("Failed to register commands :< {e}");
        }
    }
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let Interaction::Command(command) = interaction else {
            return;
        };
        if command.data.name != "timer" {
            return;
        }
        let mut seconds: Option<u64> = None;
        let mut note = String::from("idk..");
        for option in &command.data.options {
            match option.name.as_str() {
                "seconds" => seconds = option.value.as_i64().map(|v| v as u64),
                "note" => note = option.value.as_str().unwrap_or("Timer").to_string(),
                _=> {}
            }
        }
        let Some(seconds) = seconds else {
            let msg = CreateInteractionResponseMessage::new().content("I need a number of secondsssss :<");
            let _ = command
                .create_response(&ctx.http, CreateInteractionResponse::Message(msg.ephemeral(true)))
                .await;
            return;
        };
        let ack = CreateInteractionResponseMessage::new()
            .content(format!("Timer set for umm... {seconds} seconds!!! cause of {note}"))
            .ephemeral(false);
        if let Err(e) = command
            .create_response(&ctx.http, CreateInteractionResponse::Message(ack))
            .await
        {
            eprintln!("couldn't acknowledge interaction :< {e}");
            return;
        }
         let channel_target = match command.guild_id {
            Some(guild_id) if ctx.cache.guild(guild_id).is_some() => Some(command.channel_id),
            _ => None,
        };
        let http = ctx.http.clone();
        let user_id = command.user.id;
        let text = format!(
            "Time's up! {} you b-baka!! ur {note} is due",
            command.user.mention()
        );
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
            let result = match channel_target {
                Some(channel_id) => channel_id.say(&http, text).await.map(|_| ()),
                None => match user_id.create_dm_channel(&http).await {
                    Ok(dm) => dm.say(&http,text).await.map(|_| ()),
                    Err(e) => Err(e),
                },
        
            };
            if let Err(e) = result {
                eprintln!("couldn't deliver da timer message :< {e}")
            }
        });
    }
    async fn message(&self, ctx: Context, msg: Message){
        if msg.author.bot {
            return;
        }
        let content = msg.content.to_lowercase();

        // True if the message contains `word` as a whole word (punctuation ignored).
        let has_word = |word: &str| {
            content
                .split(|c: char| !c.is_alphanumeric())
                .any(|piece| piece == word)
        };

        if has_word("demoncat") {
            if let Err(e) = msg.channel_id.say(&ctx.http, "THE ONE AND ONLY! :3").await {
                eprintln!("Couldn't send the message :< {e}");
            }       
        } else if has_word("xii") {
            if let Err(e) = msg.channel_id.say(&ctx.http, "OMG THE GOAT XIII KYAAA THE BEST EVER NEVER TO BE REPLACED BY ANYONEEEE").await {
                eprintln!("Couldn't send the message :< {e}");
            }       
        } else if has_word("fempid") {
            if let Err(e) = msg.channel_id.say(&ctx.http, "AWWWHHH CUTE PUPPYYY *pet pet*").await {
                eprintln!("Couldn't send the message :< {e}");
            }       
        } else if has_word("hi") {
            if let Err(e) = msg.channel_id.say(&ctx.http, "HAIII HRUUU").await {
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
    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;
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

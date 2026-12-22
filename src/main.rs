use serenity::Error as SerenityError;
use serenity::all::{
    Client, Command, CommandInteraction, CommandOptionType, Context, CreateAttachment,
    CreateCommand, CreateCommandOption, CreateInteractionResponse,
    CreateInteractionResponseMessage, EditInteractionResponse, EventHandler, GatewayIntents,
    InstallationContext, Interaction, InteractionContext, Mentionable, Message, Ready,
};
struct Handler;
#[serenity::async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("Successfully logged in as {}!!", ready.user.name);
        Command::set_global_commands(&ctx.http, commands())
            .await
            .expect("couldn't register the slash commands :<");
    }
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let Interaction::Command(command) = interaction else {
            return;
        };
        update_stats(|stats| stats.commands += 1);
        let result = match command.data.name.as_str() {
            "ping" => handle_ping(&ctx, &command).await,
            "mizuena" => handle_mizuena(&ctx, &command).await,
            "timer" | "reminder" => handle_timer(&ctx, &command).await,
            "rip" => handle_rip(&ctx, &command).await,
            "explode" => handle_explode(&ctx, &command).await,
            "tomato" => handle_tomato(&ctx, &command).await,
            "wotd" => handle_wotd(&ctx, &command).await,
            "uses" => handle_uses(&ctx, &command).await,
            "help" => handle_help(&ctx, &command).await,
            _ => return,
        };
        result.expect("a command handler ran into a problem :<");
    }
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot {
            return;
        }
        let content = msg.content.to_lowercase();
        let has_word = |word: &str| {
            content
                .split(|c: char| !c.is_alphanumeric())
                .any(|piece| piece == word)
        };
        if let Some(reactor) = REACTORS.iter().find(|r| has_word(r.trigger)) {
            msg.channel_id
                .say(&ctx.http, reactor.reply)
                .await
                .expect("couldn't send a reaction reply :<");
            update_stats(|stats| stats.reactions += 1);
        }

        if msg.content == "$ping" {
            msg.channel_id
                .say(&ctx.http, "PONG!!")
                .await
                .expect("couldn't reply to $ping :<");
        }
        if let Some(arg) = msg
            .content
            .strip_prefix("$timer ")
            .or_else(|| msg.content.strip_prefix("$reminder "))
        {
            let arg = arg.trim();
            let (duration_text, reminder) = match arg.split_once(' ') {
                Some((duration, rest)) => (duration, rest.trim()),
                None => (arg, ""),
            };
            let Some(seconds) = parse_duration(duration_text) else {
                msg.channel_id
                    .say(&ctx.http, "Usage: $timer 10s | 5m | 1h | smth smth")
                    .await
                    .expect("couldn't send the timer usage :<");
                return;
            };
            let reminder_text = if reminder.is_empty() {
                "Timer".to_string()
            } else {
                reminder.to_string()
            };
            let channel_id = msg.channel_id;
            let http = ctx.http.clone();
            msg.channel_id
                .say(&ctx.http, format!("Timer set for uhhhh... {seconds} seconds!! Cause ur forgetfu- i mean {reminder_text} :p"))
                .await
                .expect("couldn't confirm the timer :<");
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
                channel_id
                    .say(&http, format!("Time's up!... I SAID TIME'S UP!!! reminder: {seconds}s for {reminder_text}"))
                    .await
                    .expect("couldn't send the timer reminder :<");
            });
        }
    }
}
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN is missing... i can't log in without it :<");
    let intents =
        GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("couldn't build the discord client :<");
    client.start().await.expect("couldn't start the bot :<");
}

struct Reactor {
    trigger: &'static str,
    reply: &'static str,
}
const fn new_reactor(trigger: &'static str, reply: &'static str) -> Reactor {
    Reactor { trigger, reply }
}
const REACTORS: &[Reactor] = &[
    new_reactor("mizu5", "NO PLEASE... don't mention it..."),
    new_reactor("hru", "I'M GREAT TY WBU?"),
    new_reactor("wbu", "I SAID I'M GREATT WBU?"),
    new_reactor("demoncat", "THE ONE AND ONLY! :3"),
    new_reactor(
        "xii",
        "OMG THE GOAT XIII KYAAA THE BEST EVER NEVER TO BE REPLACED BY ANYONEEEE",
    ),
    new_reactor("fempid", "AWWWHHH CUTE PUPPYYY *pet pet*"),
    new_reactor("hi", "HAIIIHAII HRUUU"),
    new_reactor("wow", "D-don’t wow me... wow yourself!"),
];
fn new_cmd(name: &str, description: &str) -> CreateCommand {
    CreateCommand::new(name)
        .description(description)
        .integration_types(vec![InstallationContext::Guild, InstallationContext::User])
        .contexts(vec![
            InteractionContext::Guild,
            InteractionContext::BotDm,
            InteractionContext::PrivateChannel,
        ])
}
fn timer_cmd(name: &str, description: &str) -> CreateCommand {
    new_cmd(name, description)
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
}
fn commands() -> Vec<CreateCommand> {
    let help = new_cmd("help", "display commands and options");
    let ping = new_cmd("ping", "ping le bot");
    let mizuena = new_cmd("mizuena", "displays a random mizuena image🤑").add_option(
        CreateCommandOption::new(
            CommandOptionType::Boolean,
            "nsfw",
            "allow nsfw images (default: sfw)",
        )
        .required(false),
    );
    let timer = timer_cmd("timer", "set a timer for smth");
    let reminder = timer_cmd("reminder", "set a timer for smth");
    let rip = new_cmd("rip", "rip someone's pfp apart #brutal").add_option(
        CreateCommandOption::new(CommandOptionType::User, "user", "whose pfp to rip")
            .required(true),
    );
    let explode = new_cmd("explode", "explode someone's pfp #brutal").add_option(
        CreateCommandOption::new(CommandOptionType::User, "user", "whose pfp to explode")
            .required(true),
    );
    let tomato = new_cmd("tomato", "throw tomatoes at someone's pfp").add_option(
        CreateCommandOption::new(CommandOptionType::User, "user", "whose pfp to throw at")
            .required(true),
    );
    let wotd = new_cmd("wotd", "urban dictionary word of the day");
    let uses = new_cmd("uses", "how many commands and reactions i did");
    vec![ping, mizuena, timer, reminder, rip, explode, tomato, wotd, uses, help]
}
const STATS_FILE: &str = "stats.txt";
static STATS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[derive(Default)]
struct Stats {
    commands: u64,
    reactions: u64,
}
fn load_stats() -> Stats {
    let mut stats = Stats::default();
    let Ok(text) = std::fs::read_to_string(STATS_FILE) else {
        return stats;
    };
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("commands=") {
            stats.commands = value.trim().parse().unwrap_or(0);
        } else if let Some(value) = line.strip_prefix("reactions=") {
            stats.reactions = value.trim().parse().unwrap_or(0);
        }
    }
    stats
}
fn update_stats(update: impl FnOnce(&mut Stats)) {
    let _guard = STATS_LOCK.lock().expect("the stats lock broke :<");
    let mut stats = load_stats();
    update(&mut stats);
    let text = format!(
        "commands={}\nreactions={}\n",
        stats.commands, stats.reactions
    );
    std::fs::write(STATS_FILE, text).expect("couldn't save the stats :<");
}
async fn handle_uses(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let stats = load_stats();
    let total = stats.commands + stats.reactions;
    let msg = CreateInteractionResponseMessage::new()
        .content(format!(
            "commands used: {}\nreaction messages: {}\ntotal: {}",
            stats.commands, stats.reactions, total
        ))
        .ephemeral(false);
    command
        .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
        .await
        .expect("couldn't send the /uses reply :<");
    Ok(())
}
async fn handle_help(_ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let content = concat!(
        "## H-here is the list you asked for...baka...\n",
        "> ping\n",
        "-# make sure the bot is here >o<\n",
        "> mizuena [nsfw]\n",
        "-# show a random mizuena image from danbooru ($ .$)\n",
        "> timer <seconds> [note]\n",
        "-# set yourself a timer so you don't forget smth :p\n",
        "> reminder <seconds> [note]\n",
        "-# /timer but nightcore and cooler #hopecore\n",
        "> rip <user>\n",
        "-# rip the user's pfp apart (very evil)\n",
        "> explode <user>\n",
        "-# BLOW the user's pfp apart (ALSO very evil)\n",
        "> tomato <user>\n",
        "-# throw tomatoes at the user's pfp (not as evil but still very evil)\n",
        "> wotd\n",
        "-# urban dictionary word of the day :0\n",
        "> uses\n",
        "-# how many commands and reactions i did\n",
        "> help\n",
        "-# this list :3\n",
    );
    // Serenity 0.12 doesn't support Components V2 yet, so send the raw
    // interaction callback with a Container (type 17) and TextDisplay (type 10).
    let payload = serde_json::json!({
        "type": 4,
        "data": {
            "flags": 1 << 15,
            "components": [{
                "type": 17,
                "accent_color": 0xFFB6C1,
                "components": [{
                    "type": 10,
                    "content": content
                }]
            }]
        }
    });
    let url = format!(
        "https://discord.com/api/v10/interactions/{}/{}/callback",
        command.id, command.token
    );
    let response = reqwest::Client::new()
        .post(url)
        .json(&payload)
        .send()
        .await
        .expect("couldn't send the /help reply :<");
    if !response.status().is_success() {
        panic!(
            "discord rejected the /help reply: {} {}",
            response.status(),
            response.text().await.unwrap_or_default()
        );
    }
    Ok(())
}
async fn handle_ping(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let msg = CreateInteractionResponseMessage::new()
        .content("H-hmph!! i'm here... i guess..")
        .ephemeral(false);
    command
        .create_response(&ctx.http, CreateInteractionResponse::Message(msg))
        .await
        .expect("couldn't send the /ping reply :<");
    Ok(())
}
#[derive(serde::Deserialize)]
struct DanbooruPost {
    id: Option<u64>,
    source: Option<String>,
    file_url: Option<String>,
    large_file_url: Option<String>,
    file_ext: Option<String>,
}
async fn handle_mizuena(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let nsfw = command
        .data
        .options
        .iter()
        .find(|o| o.name == "nsfw")
        .and_then(|o| o.value.as_bool())
        .unwrap_or(false);
    command
        .defer(&ctx.http)
        .await
        .expect("couldn't defer /mizuena :<");
    let tags = if nsfw {
        "akiyama_mizuki shinonome_ena rating:explicit"
    } else {
        "akiyama_mizuki shinonome_ena rating:general"
    };
    let client = reqwest::Client::builder()
        .user_agent("mizubot/0.1")
        .build()
        .expect("couldn't build the danbooru client :<");
    let posts: Vec<DanbooruPost> = client
        .get("https://danbooru.donmai.us/posts.json")
        .query(&[("tags", tags), ("limit", "100")])
        .send()
        .await
        .expect("couldn't ask danbooru for mizuena :<")
        .json()
        .await
        .expect("danbooru sent back something unreadable :<");
    let images: Vec<(String, String, String)> = posts
        .into_iter()
        .filter_map(|post| {
            let ext = post.file_ext?;
            if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp") {
                return None;
            }
            let url = post.large_file_url.or(post.file_url)?;
            let original = post
                .source
                .filter(|source| source.starts_with("http"))
                .unwrap_or_else(|| {
                    format!(
                        "https://danbooru.donmai.us/posts/{}",
                        post.id.unwrap_or(0)
                    )
                });
            Some((url, ext, original))
        })
        .collect();
    if images.is_empty() {
        let msg = EditInteractionResponse::new().content("couldn't find any mizuena images :<");
        command
            .edit_response(&ctx.http, msg)
            .await
            .expect("couldn't send the no-mizuena message :<");
        return Ok(());
    }
    let idx = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the system clock did something weird :<")
        .subsec_nanos() as usize
        % images.len();
    let (url, ext, original) = &images[idx];
    let bytes = client
        .get(url)
        .send()
        .await
        .expect("couldn't download the mizuena image :<")
        .bytes()
        .await
        .expect("couldn't read the mizuena image :<");
    let content = format!("here's the mizuena [image]({original}) you NEEDED :3");
    let msg = EditInteractionResponse::new()
        .content(content)
        .new_attachment(CreateAttachment::bytes(bytes, format!("mizuena.{ext}")));
    command
        .edit_response(&ctx.http, msg)
        .await
        .expect("couldn't send the mizuena image :<");
    Ok(())
}
const WOTD_FEED: &str = "https://www.urbandictionary.com/daily.rss";
fn parse_wotd(xml: &str) -> Option<(String, String, String)> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    let item = doc.descendants().find(|n| n.has_tag_name("item"))?;
    let field = |tag: &str| -> Option<String> {
        let node = item.children().find(|n| n.has_tag_name(tag))?;
        let text: String = node
            .descendants()
            .filter(|n| n.is_text())
            .filter_map(|n| n.text())
            .collect();
        let text = text.replace("\r\n", "\n").trim().to_string();
        (!text.is_empty()).then_some(text)
    };
    Some((field("title")?, field("description")?, field("link")?))
}
fn truncate_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    if max <= 3 {
        return text.chars().take(max).collect();
    }
    let mut out: String = text.chars().take(max - 3).collect();
    out.push_str("...");
    out
}
fn format_wotd(title: &str, definition: &str, link: &str) -> String {
    const LIMIT: usize = 2000;
    let title = truncate_chars(title, 100);
    let link = link.replacen("http://", "https://", 1);
    let header = format!("**{title}** - LE Urban Dictionary Word of the Day :p\n");
    let footer = format!("\n{link}");
    let budget = LIMIT.saturating_sub(header.chars().count() + footer.chars().count());
    let definition = truncate_chars(definition, budget);
    format!("{header}{definition}{footer}")
}
async fn handle_wotd(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    command
        .defer(&ctx.http)
        .await
        .expect("couldn't defer /wotd :<");
    let client = reqwest::Client::builder()
        .user_agent("mizubot/0.1")
        .build()
        .expect("couldn't build the urban dictionary client :<");
    let content = match client.get(WOTD_FEED).send().await {
        Ok(response) => match response.text().await {
            Ok(xml) => match parse_wotd(&xml) {
                Some((title, definition, link)) => format_wotd(&title, &definition, &link),
                None => "couldn't read the word of the day :<".to_string(),
            },
            Err(_) => "couldn't read the urban dictionary feed :<".to_string(),
        },
        Err(_) => "couldn't ask urban dictionary for the word of the day :<".to_string(),
    };
    let msg = EditInteractionResponse::new().content(content);
    command
        .edit_response(&ctx.http, msg)
        .await
        .expect("couldn't send the word of the day :<");
    Ok(())
}
async fn handle_timer(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let mut seconds = 0u64;
    let mut note = String::from("idk..");
    for option in &command.data.options {
        match option.name.as_str() {
            "seconds" => {
                seconds = option
                    .value
                    .as_i64()
                    .expect("the timer seconds were missing :<") as u64
            }
            "note" => {
                note = option
                    .value
                    .as_str()
                    .expect("the timer note was missing :<")
                    .to_string()
            }
            _ => {}
        }
    }
    let ack = CreateInteractionResponseMessage::new()
        .content(format!(
            "Timer set for umm... {seconds} seconds!!! cause of {note}"
        ))
        .ephemeral(false);
    command
        .create_response(&ctx.http, CreateInteractionResponse::Message(ack))
        .await
        .expect("couldn't send the timer confirmation :<");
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
        match channel_target {
            Some(channel_id) => channel_id
                .say(&http, text)
                .await
                .expect("couldn't send the timer reminder in the channel :<"),
            None => user_id
                .create_dm_channel(&http)
                .await
                .expect("couldn't open a dm for the timer reminder :<")
                .say(&http, text)
                .await
                .expect("couldn't send the timer reminder in dms :<"),
        };
    });
    Ok(())
}
async fn handle_rip(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let user = command
        .data
        .options
        .iter()
        .find(|o| o.name == "user")
        .and_then(|o| o.value.as_user_id())
        .and_then(|id| command.data.resolved.users.get(&id))
        .cloned()
        .unwrap_or_else(|| command.user.clone());
    command
        .defer(&ctx.http)
        .await
        .expect("couldn't defer /rip :<");
    let bytes = reqwest::get(user.static_face())
        .await
        .expect("couldn't fetch the pfp for /rip :<")
        .bytes()
        .await
        .expect("couldn't read the pfp for /rip :<");
    let gif = tokio::task::spawn_blocking(move || render_rip_gif(&bytes))
        .await
        .expect("the rip renderer crashed :<")
        .expect("couldn't make the rip gif :<");
    let content = format!("ripped {}'s pfp  bwehehehe :3", user.mention());
    let msg = EditInteractionResponse::new()
        .content(content)
        .new_attachment(CreateAttachment::bytes(gif, "rip.gif"));
    command
        .edit_response(&ctx.http, msg)
        .await
        .expect("couldn't send the rip gif :<");
    Ok(())
}
fn render_rip_gif(avatar: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    const W: u32 = 512;
    const H: u32 = 512;
    const AVATAR: u32 = 352;
    const FRAMES: u32 = 24;
    const MAX_GAP: f32 = 50.0;
    const AMP: f32 = 34.0;
    let source = image::load_from_memory(avatar)
        .expect("the pfp wasn't a valid image for /rip :<")
        .to_rgba8();
    let avatar = image::imageops::resize(
        &source,
        AVATAR,
        AVATAR,
        image::imageops::FilterType::Lanczos3,
    );
    let half_w = AVATAR / 2;
    let center_cut = AVATAR as f32 / 2.0 - 0.5;
    let mut vertices = vec![(0.0f32, center_cut)];
    for i in 0..10 {
        let y = (i as f32 + 0.5) * AVATAR as f32 / 10.0;
        let offset = if i % 2 == 0 { AMP } else { -AMP };
        vertices.push((y, center_cut + offset));
    }
    vertices.push((AVATAR as f32, center_cut));
    let mut cut = Vec::with_capacity(AVATAR as usize);
    for row in 0..AVATAR as usize {
        let y = row as f32;
        let mut cut_x = center_cut;
        for w in vertices.windows(2) {
            let (y0, x0) = w[0];
            let (y1, x1) = w[1];
            if y >= y0 && y <= y1 {
                cut_x = x0 + (x1 - x0) * ((y - y0) / (y1 - y0));
                break;
            }
        }
        cut.push(cut_x);
    }
    let render_half = |pixels: &mut [u8], cx: f32, cy: f32, angle: f32, is_left: bool| {
        let cos = angle.cos();
        let sin = angle.sin();
        let hw = half_w as f32 / 2.0;
        let hh = AVATAR as f32 / 2.0;
        let hw_ext = hw + AMP + 2.0;
        let ex = cos.abs() * hw_ext + sin.abs() * hh;
        let ey = sin.abs() * hw_ext + cos.abs() * hh;
        let x0 = (cx - ex).floor().max(0.0) as u32;
        let x1 = (cx + ex).ceil().min(W as f32) as u32;
        let y0 = (cy - ey).floor().max(0.0) as u32;
        let y1 = (cy + ey).ceil().min(H as f32) as u32;
        let center_x = if is_left { hw } else { hw + half_w as f32 };
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - cx;
                let u = cos * dx + sin * dy;
                let v = -sin * dx + cos * dy;
                let sx = u + center_x - 0.5;
                let sy = v + hh - 0.5;
                if sx < -0.5
                    || sx > (AVATAR - 1) as f32 + 0.5
                    || sy < -0.5
                    || sy > (AVATAR - 1) as f32 + 0.5
                {
                    continue;
                }
                let row = sy.round().clamp(0.0, (AVATAR - 1) as f32) as usize;
                let cut_x = cut[row];
                if (is_left && sx >= cut_x) || (!is_left && sx < cut_x) {
                    continue;
                }
                let sample_x = sx.clamp(0.0, (AVATAR - 1) as f32);
                let sample_y = sy.clamp(0.0, (AVATAR - 1) as f32);
                let Some(p) = image::imageops::interpolate_bilinear(&avatar, sample_x, sample_y)
                else {
                    continue;
                };
                let idx = ((y * W + x) * 4) as usize;
                pixels[idx..idx + 4].copy_from_slice(&p.0);
            }
        }
    };
    let mut frames = Vec::with_capacity(FRAMES as usize);
    let half_cx = (W - AVATAR) as f32 / 2.0 + half_w as f32 / 2.0;
    let cy = H as f32 / 2.0;
    for f in 0..FRAMES {
        let t = f as f32 / (FRAMES - 1) as f32;
        let eased = t * t * (3.0 - 2.0 * t);
        let gap = eased * MAX_GAP;
        let angle = eased * 10.0_f32.to_radians();
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        render_half(&mut pixels, half_cx - gap, cy, -angle, true);
        render_half(&mut pixels, half_cx + half_w as f32 + gap, cy, angle, false);
        frames.push(pixels);
    }
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, W as u16, H as u16, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        for mut pixels in frames {
            let mut frame = gif::Frame::from_rgba_speed(W as u16, H as u16, &mut pixels, 10);
            frame.delay = 5;
            frame.dispose = gif::DisposalMethod::Background;
            encoder.write_frame(&frame)?;
        }
    }
    Ok(out)
}
async fn handle_explode(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let user = command
        .data
        .options
        .iter()
        .find(|o| o.name == "user")
        .and_then(|o| o.value.as_user_id())
        .and_then(|id| command.data.resolved.users.get(&id))
        .cloned()
        .unwrap_or_else(|| command.user.clone());
    command
        .defer(&ctx.http)
        .await
        .expect("couldn't defer /explode :<");
    let bytes = reqwest::get(user.static_face())
        .await
        .expect("couldn't fetch the pfp for /explode :<")
        .bytes()
        .await
        .expect("couldn't read the pfp for /explode :<");
    let gif = tokio::task::spawn_blocking(move || render_explode_gif(&bytes))
        .await
        .expect("the explode renderer crashed :<")
        .expect("couldn't make the explode gif :<");
    let content = format!("blew up {}!! kaboom heheheh :3", user.mention());
    let msg = EditInteractionResponse::new()
        .content(content)
        .new_attachment(CreateAttachment::bytes(gif, "explode.gif"));
    command
        .edit_response(&ctx.http, msg)
        .await
        .expect("couldn't send the explode gif :<");
    Ok(())
}
async fn handle_tomato(ctx: &Context, command: &CommandInteraction) -> Result<(), SerenityError> {
    let user = command
        .data
        .options
        .iter()
        .find(|o| o.name == "user")
        .and_then(|o| o.value.as_user_id())
        .and_then(|id| command.data.resolved.users.get(&id))
        .cloned()
        .unwrap_or_else(|| command.user.clone());
    command
        .defer(&ctx.http)
        .await
        .expect("couldn't defer /tomato :<");
    let bytes = reqwest::get(user.static_face())
        .await
        .expect("couldn't fetch the pfp for /tomato :<")
        .bytes()
        .await
        .expect("couldn't read the pfp for /tomato :<");
    let gif = tokio::task::spawn_blocking(move || render_tomato_gif(&bytes))
        .await
        .expect("the tomato renderer crashed :<")
        .expect("couldn't make the tomato gif :<");
    let content = format!("threw tomatoes at {}!! splat hehe :3", user.mention());
    let msg = EditInteractionResponse::new()
        .content(content)
        .new_attachment(CreateAttachment::bytes(gif, "tomato.gif"));
    command
        .edit_response(&ctx.http, msg)
        .await
        .expect("couldn't send the tomato gif :<");
    Ok(())
}
const EXPLOSION_GIF: &[u8] = include_bytes!("../assets/explosion.gif");
const TOMATO_GIF: &[u8] = include_bytes!("../assets/tomato-throw.gif");
fn decode_gif(
    bytes: &[u8],
) -> Result<(u32, u32, Vec<(Vec<u8>, u16)>), Box<dyn std::error::Error + Send + Sync>> {
    let mut opts = gif::DecodeOptions::new();
    opts.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = opts.read_info(std::io::Cursor::new(bytes))?;
    let width = decoder.width() as usize;
    let height = decoder.height() as usize;
    let mut canvas = vec![0u8; width * height * 4];
    let mut frames = Vec::new();
    let mut prev: Option<((usize, usize, usize, usize), gif::DisposalMethod, Vec<u8>)> = None;
    while let Some(frame) = decoder.read_next_frame()? {
        if let Some((rect, dispose, saved)) = prev.take() {
            match dispose {
                gif::DisposalMethod::Background => {
                    let (left, top, fw, fh) = rect;
                    for y in top..(top + fh).min(height) {
                        for x in left..(left + fw).min(width) {
                            let di = (y * width + x) * 4;
                            canvas[di..di + 4].fill(0);
                        }
                    }
                }
                gif::DisposalMethod::Previous => canvas = saved,
                _ => {}
            }
        }
        let saved = if frame.dispose == gif::DisposalMethod::Previous {
            Some(canvas.clone())
        } else {
            None
        };
        let left = frame.left as usize;
        let top = frame.top as usize;
        let fw = frame.width as usize;
        let fh = frame.height as usize;
        for y in 0..fh {
            for x in 0..fw {
                let si = (y * fw + x) * 4;
                let a = frame.buffer[si + 3];
                if a == 0 || left + x >= width || top + y >= height {
                    continue;
                }
                let di = ((top + y) * width + left + x) * 4;
                if a == 255 {
                    canvas[di..di + 4].copy_from_slice(&frame.buffer[si..si + 4]);
                } else {
                    let sa = a as f32 / 255.0;
                    let da = canvas[di + 3] as f32 / 255.0;
                    let out_a = sa + da * (1.0 - sa);
                    if out_a > 0.0 {
                        for c in 0..3 {
                            canvas[di + c] = ((frame.buffer[si + c] as f32 * sa
                                + canvas[di + c] as f32 * da * (1.0 - sa))
                                / out_a) as u8;
                        }
                        canvas[di + 3] = (out_a * 255.0) as u8;
                    }
                }
            }
        }
        let delay = if frame.delay == 0 { 10 } else { frame.delay };
        frames.push((canvas.clone(), delay));
        prev = Some((
            (left, top, fw, fh),
            frame.dispose,
            saved.unwrap_or_default(),
        ));
    }
    Ok((width as u32, height as u32, frames))
}
fn render_explode_gif(avatar: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    const W: u32 = 512;
    const H: u32 = 512;
    const AVATAR: u32 = 269;
    const EXP_H: u32 = 794;
    const EXP_W: u32 = 564;
    const INTRO_FRAMES: u32 = 5;
    const INTRO_DELAY: u16 = 10;
    // Skip the first smaller explosion and keep only the big second blast (frames 9..17).
    const EXPLOSION_START_FRAME: usize = 9;
    // The pfp disappears near the end of the big blast.
    const PFP_GONE_AT: usize = 5;
    let source = image::load_from_memory(avatar)
        .expect("the pfp wasn't a valid image for /explode :<")
        .to_rgba8();
    let avatar = image::imageops::resize(
        &source,
        AVATAR,
        AVATAR,
        image::imageops::FilterType::Lanczos3,
    );
    let (explosion_w, explosion_h, explosion_frames) =
        decode_gif(EXPLOSION_GIF).expect("couldn't decode the explosion gif :<");
    let ax = (W - AVATAR) / 2;
    let ay = (H - AVATAR) / 2;
    let ex = (W as i32 - EXP_W as i32) / 2;
    let ey = (H as i32 - EXP_H as i32) / 2;
    let draw_avatar = |pixels: &mut [u8]| {
        for y in 0..AVATAR {
            for x in 0..AVATAR {
                let p = avatar.get_pixel(x, y).0;
                let di = (((ay + y) * W + ax + x) * 4) as usize;
                if p[3] == 255 {
                    pixels[di..di + 4].copy_from_slice(&p);
                } else if p[3] > 0 {
                    let a = p[3] as f32 / 255.0;
                    let da = pixels[di + 3] as f32 / 255.0;
                    let out_a = a + da * (1.0 - a);
                    for c in 0..3 {
                        pixels[di + c] = ((p[c] as f32 * a
                            + pixels[di + c] as f32 * da * (1.0 - a))
                            / out_a) as u8;
                    }
                    pixels[di + 3] = (out_a * 255.0) as u8;
                } else {
                    pixels[di..di + 4].fill(0);
                }
            }
        }
    };
    let mut frames: Vec<(Vec<u8>, u16)> = Vec::new();
    for _ in 0..INTRO_FRAMES {
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        draw_avatar(&mut pixels);
        frames.push((pixels, INTRO_DELAY));
    }
    for (i, (frame, delay)) in explosion_frames
        .iter()
        .skip(EXPLOSION_START_FRAME)
        .enumerate()
    {
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        if i < PFP_GONE_AT {
            draw_avatar(&mut pixels);
        }
        let expl = image::imageops::resize(
            &image::RgbaImage::from_raw(explosion_w, explosion_h, frame.clone())
                .expect("an explosion frame had the wrong size :<"),
            EXP_W,
            EXP_H,
            image::imageops::FilterType::Lanczos3,
        );
        for y in 0..EXP_H {
            for x in 0..EXP_W {
                let px_x = ex + x as i32;
                let px_y = ey + y as i32;
                if px_x < 0 || px_y < 0 || px_x >= W as i32 || px_y >= H as i32 {
                    continue;
                }
                let p = expl.get_pixel(x, y).0;
                if p[3] == 0 {
                    continue;
                }
                let di = ((px_y as u32 * W + px_x as u32) * 4) as usize;
                if p[3] == 255 || pixels[di + 3] == 0 {
                    pixels[di] = p[0];
                    pixels[di + 1] = p[1];
                    pixels[di + 2] = p[2];
                    pixels[di + 3] = p[3];
                } else {
                    let sa = p[3] as f32 / 255.0;
                    let da = pixels[di + 3] as f32 / 255.0;
                    let out_a = sa + da * (1.0 - sa);
                    for c in 0..3 {
                        pixels[di + c] = ((p[c] as f32 * sa
                            + pixels[di + c] as f32 * da * (1.0 - sa))
                            / out_a) as u8;
                    }
                    pixels[di + 3] = (out_a * 255.0) as u8;
                }
            }
        }
        for px in pixels.chunks_exact_mut(4) {
            if px[3] < 128 {
                px.fill(0);
            } else {
                px[3] = 255;
            }
        }
        frames.push((pixels, *delay));
    }
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, W as u16, H as u16, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        for (mut pixels, delay) in frames {
            let mut frame = gif::Frame::from_rgba_speed(W as u16, H as u16, &mut pixels, 10);
            frame.delay = delay;
            // Clear each frame to transparency before the next one so the pfp
            // actually disappears instead of showing through transparent pixels.
            frame.dispose = gif::DisposalMethod::Background;
            encoder.write_frame(&frame)?;
        }
    }
    Ok(out)
}
fn render_tomato_gif(avatar: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    const W: u32 = 512;
    const H: u32 = 512;
    const AVATAR: u32 = 269;
    const TOMATO_H: u32 = 512;
    const TOMATO_W: u32 = 410;
    const INTRO_FRAMES: u32 = 5;
    const INTRO_DELAY: u16 = 10;
    // All four tomatoes have landed and their splats stopped moving by this frame.
    const TOMATO_END_FRAME: usize = 116;
    let source = image::load_from_memory(avatar)
        .expect("the pfp wasn't a valid image for /tomato :<")
        .to_rgba8();
    let avatar = image::imageops::resize(
        &source,
        AVATAR,
        AVATAR,
        image::imageops::FilterType::Lanczos3,
    );
    let (src_w, src_h, tomato_frames) =
        decode_gif(TOMATO_GIF).expect("couldn't decode the tomato gif :<");
    let crop_left = src_w * 10 / 100;
    let crop_right = src_w * 50 / 100;
    let crop_top = src_h * 25 / 100;
    let crop_bottom = src_h * 25 / 100;
    let crop_w = src_w - crop_left - crop_right;
    let crop_h = src_h - crop_top - crop_bottom;
    let ax = (W - AVATAR) / 2;
    let ay = (H - AVATAR) / 2;
    let ex = (W as i32 - TOMATO_W as i32) / 2;
    let ey = (H as i32 - TOMATO_H as i32) / 2;
    let draw_avatar = |pixels: &mut [u8]| {
        for y in 0..AVATAR {
            for x in 0..AVATAR {
                let p = avatar.get_pixel(x, y).0;
                let di = (((ay + y) * W + ax + x) * 4) as usize;
                if p[3] == 255 {
                    pixels[di..di + 4].copy_from_slice(&p);
                } else if p[3] > 0 {
                    let a = p[3] as f32 / 255.0;
                    let da = pixels[di + 3] as f32 / 255.0;
                    let out_a = a + da * (1.0 - a);
                    for c in 0..3 {
                        pixels[di + c] = ((p[c] as f32 * a
                            + pixels[di + c] as f32 * da * (1.0 - a))
                            / out_a) as u8;
                    }
                    pixels[di + 3] = (out_a * 255.0) as u8;
                } else {
                    pixels[di..di + 4].fill(0);
                }
            }
        }
    };
    let mut frames: Vec<(Vec<u8>, u16)> = Vec::new();
    for _ in 0..INTRO_FRAMES {
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        draw_avatar(&mut pixels);
        frames.push((pixels, INTRO_DELAY));
    }
    for (i, (frame, delay)) in tomato_frames
        .iter()
        .take(TOMATO_END_FRAME + 1)
        .enumerate()
    {
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        draw_avatar(&mut pixels);
        let src_frame = image::RgbaImage::from_raw(src_w, src_h, frame.clone())
            .expect("a tomato frame had the wrong size :<");
        let cropped = image::imageops::crop_imm(
            &src_frame,
            crop_left,
            crop_top,
            crop_w,
            crop_h,
        )
        .to_image();
        let tomato = image::imageops::resize(
            &cropped,
            TOMATO_W,
            TOMATO_H,
            image::imageops::FilterType::Lanczos3,
        );
        for y in 0..TOMATO_H {
            for x in 0..TOMATO_W {
                let px_x = ex + x as i32;
                let px_y = ey + y as i32;
                if px_x < 0 || px_y < 0 || px_x >= W as i32 || px_y >= H as i32 {
                    continue;
                }
                let p = tomato.get_pixel(x, y).0;
                if p[3] == 0 {
                    continue;
                }
                let di = ((px_y as u32 * W + px_x as u32) * 4) as usize;
                if p[3] == 255 || pixels[di + 3] == 0 {
                    pixels[di] = p[0];
                    pixels[di + 1] = p[1];
                    pixels[di + 2] = p[2];
                    pixels[di + 3] = p[3];
                } else {
                    let sa = p[3] as f32 / 255.0;
                    let da = pixels[di + 3] as f32 / 255.0;
                    let out_a = sa + da * (1.0 - sa);
                    for c in 0..3 {
                        pixels[di + c] = ((p[c] as f32 * sa
                            + pixels[di + c] as f32 * da * (1.0 - sa))
                            / out_a) as u8;
                    }
                    pixels[di + 3] = (out_a * 255.0) as u8;
                }
            }
        }
        for px in pixels.chunks_exact_mut(4) {
            if px[3] < 128 {
                px.fill(0);
            } else {
                px[3] = 255;
            }
        }
        let faster_delay = (((i + 1) * *delay as usize * 2) / 3
            - (i * *delay as usize * 2) / 3) as u16;
        frames.push((pixels, faster_delay.max(1)));
    }
    frames
        .last_mut()
        .expect("there were no tomato frames to hold :<")
        .1 = 180;
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, W as u16, H as u16, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        for (mut pixels, delay) in frames {
            let mut frame = gif::Frame::from_rgba_speed(W as u16, H as u16, &mut pixels, 10);
            frame.delay = delay;
            frame.dispose = gif::DisposalMethod::Background;
            encoder.write_frame(&frame)?;
        }
    }
    Ok(out)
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


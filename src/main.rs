// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-arch-news <command>");
        eprintln!("commands: add remove list recent save load");
        return Ok(());
    }

    let mut feed = sigmaos_arch_news::NewsFeed::new();

    match args[0].as_str() {
        "add" => {
            if args.len() < 5 {
                return Err(
                    "usage: sigmaos-arch-news add <id> <title> <url> <author> [content]".into(),
                );
            }
            let content = if args.len() > 5 { &args[5] } else { "" };
            let item = sigmaos_arch_news::NewsItem {
                id: args[1].clone(),
                title: args[2].clone(),
                content: content.to_string(),
                url: args[3].clone(),
                published_at: chrono::Utc::now().to_rfc3339(),
                author: args[4].clone(),
            };
            feed.add_item(item)?;
            println!("news item '{}' added", args[1]);
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-news remove <id>".into());
            }
            feed.remove_item(&args[1]);
            println!("news item '{}' removed", args[1]);
        }
        "list" => {
            for (id, item) in &feed.items {
                println!("{}: {} by {}", id, item.title, item.author);
            }
        }
        "recent" => {
            let limit = if args.len() > 1 {
                args[1].parse::<usize>().unwrap_or(10)
            } else {
                10
            };
            for item in feed.list_recent(limit) {
                println!("{}: {} ({})", item.id, item.title, item.published_at);
            }
        }
        "save" => {
            let path = sigmaos_arch_news::NewsFeed::state_path();
            feed.save_to(&path)?;
            println!("feed saved to {}", path.display());
        }
        "load" => {
            let path = sigmaos_arch_news::NewsFeed::state_path();
            feed = sigmaos_arch_news::NewsFeed::load_from(&path)?;
            println!(
                "feed loaded from {} ({} items)",
                path.display(),
                feed.items.len()
            );
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}

use clap::{ArgAction, Parser};
use jiff::civil::DateTime;
use jiff::{Span, Zoned};
use rustautogui::RustAutoGui;
use std::{thread, time::Duration};

/// Simple utility that presses Shift every minute until a given time or duration.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Wait until this local time (e.g. "12PM", "2:30", "14:45")
    #[arg(long)]
    until: Option<String>,

    /// Run for this duration (e.g. "15min", "2h", "30s")
    #[arg(long)]
    r#for: Option<String>,

    /// Run continuously
    #[arg(long, action = ArgAction::SetTrue, default_value_t = false)]
    forever: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let now = Zoned::now();

    // Determine how many minutes to run
    let end_time = if let Some(mut until_str) = args.until {
        let meridian = if until_str.ends_with("PM") || until_str.ends_with("AM") {
            until_str = until_str[..until_str.len() - 2].to_string();
            &until_str[until_str.len() - 2..]
        } else {
            ""
        };
        let until_str = match until_str.chars().filter(|c| *c == ':').count() {
            0 => format!("{until_str}:00:00{meridian}"),
            1 => format!("{until_str}:00{meridian}"),
            2.. => format!("{until_str}{meridian}"),
        };

        // Parse a civil time like "12:30" or "2PM"
        let parsed_time: Span = if until_str.ends_with("PM") || now.hour() > 12 {
            until_str
                .to_uppercase()
                .trim_end_matches("PM")
                .to_string()
                .parse::<Span>()?
                .checked_add(Span::new().hours(12))?
        } else {
            until_str
                .to_uppercase()
                .trim_end_matches("AM")
                .to_string()
                .parse()?
        };
        println!("{parsed_time}");

        let today = now.datetime();
        let mut target: DateTime = today
            .with()
            .hour((parsed_time.get_hours() % 24) as i8)
            .minute((parsed_time.get_minutes() % 60) as i8)
            .second((parsed_time.get_seconds() % 60) as i8)
            .build()?;
        println!("{target:#?}");
        if target < now.datetime() {
            // if it's already past that time today, assume next 12 hour time
            target = target.checked_add(jiff::Span::new().hours(12))?;
        }
        target
    } else if let Some(for_str) = args.r#for {
        // Parse duration like "15min", "2h", "30s"
        let span: Span = for_str.parse()?;
        now.checked_add(span)?.datetime()
    } else if args.forever {
        now.datetime()
    } else {
        eprintln!("Please specify either --until, --for, --forever");
        std::process::exit(1);
    };

    let gui = RustAutoGui::new(false)?;

    if !args.forever {
        println!("{end_time}");
    }

    let mut i = 0;
    let mut time = Zoned::now().datetime();
    while time < end_time || args.forever {
        gui.key_down("shift")?;
        gui.key_up("shift")?;
        i += 1;
        println!("{i}....");
        let sleep_time = if args.forever {
            Span::new().seconds(60)
        } else {
            let lesser = time.saturating_add(Duration::from_secs(60)).min(end_time);
            lesser
                .since(time)
                .expect("Could not calculate sleep time on wait")
        };
        let dur: std::time::Duration = sleep_time
            .try_into()
            .expect("Sleep time failed to convert to thread sleep duration");
        println!("Sleeping for {}s", dur.as_secs());
        thread::sleep(dur);
        time = Zoned::now().datetime();
    }

    println!("Done.");
    Ok(())
}

use crate::commands::day_summaries::print_day_summary;
use crate::utils::file_io::SafeFileEdit;
use chrono::prelude::{DateTime, Local};
use std::process::exit;

use crate::units::day::{read_day, read_day_from_date_str, write_day, Day};

use crate::utils::config::{get_config, update_config, Config};

pub fn punch_in(now: &DateTime<Local>, other_args: Vec<String>) {
    if let Ok(_) = read_day(now) {
        println!("You've already clocked in for the day!");
    } else {
        let parsed_args: (String, u64) = get_other_args_for_punch_in(other_args);
        let new_day: Day = Day::new(&now, parsed_args.0, parsed_args.1, None);
        println!(
            "Clocking in for the day at '{}'",
            &new_day.get_day_start_as_str()
        );
        write_day(&new_day);
    }
}

fn get_other_args_for_punch_in(other_args: Vec<String>) -> (String, u64) {
    let default_time_to_do: u64 = get_default_day_in_minutes();
    println!(
        "Using the default time to do for the day: {} minutes",
        default_time_to_do
    );
    let punch_in_task: String;
    if other_args.len() == 0 {
        punch_in_task = get_default_punch_in_task();
        println!(
            "No start task for the day provided. Using the default value: '{}'",
            punch_in_task
        );
    } else {
        punch_in_task = other_args[0].to_owned();
    }
    println!("Remember: You can use `punch edit` to change anything about the day.");
    return (punch_in_task, default_time_to_do);
}

fn get_default_day_in_minutes() -> u64 {
    return get_config().day_in_minutes() as u64;
}

fn get_default_punch_in_task() -> String {
    return get_config().get_default_punch_in_task().to_owned();
}

pub fn punch_out(now: &DateTime<Local>, mut day: Day, other_args: Vec<String>) {
    let time_to_do_done_result: Result<bool, String> = parse_args_for_punch_out(other_args);
    if let Err(err_msg) = time_to_do_done_result {
        eprintln!("{}", err_msg);
        exit(1);
    }
    let time_to_do_done: bool = time_to_do_done_result.unwrap();
    if let Ok(_) = day.end_day_at(&now, time_to_do_done) {
        println!(
            "Punching out for the day at '{}'",
            &day.get_day_end_as_str().unwrap().trim()
        );
        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
        write_day(&day);
        match update_time_behind(day) {
            Ok(()) => (),
            Err(err_msg) => {
                eprintln!("{}", err_msg);
                exit(1);
            }
        }
    } else {
        println!("Can't punch out: Already punched out for the day!");
    }
}

fn parse_args_for_punch_out(other_args: Vec<String>) -> Result<bool, String> {
    return match other_args.len() {
        0 => Ok(false),
        1 => {
            let arg = &other_args[0];
            if (arg != "--time-to-do-done") & (arg != "-d") {
                return Err(format!("Unrecognised argument or flag: {}", arg));
            }
            return Ok(true);
        }
        _ => Err("punch out takes at most 1 argument!".to_owned()),
    };
}

pub fn take_break(now: &DateTime<Local>, other_args: Vec<String>, mut day: Day) {
    let parsed_args: Result<(Vec<String>, Option<i64>), String> = parse_args_for_pause(other_args);
    if let Err(msg) = parsed_args {
        eprintln!("{}", msg);
        exit(1);
    }
    let (name_args, minutes) = parsed_args.expect("We've handled errors");

    let resolved_break_name: Result<String, &str> = get_name_for_break(name_args);
    if let Err(msg) = resolved_break_name {
        eprintln!("{}", msg);
        exit(1);
    }
    if let Some(minutes) = minutes {
        let break_name: String = resolved_break_name.expect("We've handled errors");
        add_past_break(now, break_name, minutes, day);
        return;
    }
    let break_result: Result<(), &str> = day.start_break_at(
        resolved_break_name.expect("break_name error should already have been handled"),
        &now,
    );
    if let Ok(_) = break_result {
        println!("Taking a break at '{}'", &now);
        write_day(&day);

        if !day.has_ended() {
            day.end_day_at(&now, false)
                .expect("We should be able to end the day");
        }

        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
    } else {
        let msg = break_result.unwrap_err();
        eprintln!("{}", msg);
        exit(1);
    }
}

fn parse_args_for_pause(other_args: Vec<String>) -> Result<(Vec<String>, Option<i64>), String> {
    let mut name_args: Vec<String> = Vec::new();
    let mut minutes: Option<i64> = None;
    let mut args_iter = other_args.into_iter();
    while let Some(arg) = args_iter.next() {
        if (arg == "--minutes") | (arg == "-m") {
            if minutes.is_some() {
                return Err(format!("'{}' should only be given once!", arg));
            }
            let value: String = args_iter.next().unwrap_or_default();
            let parse_result: Result<i64, std::num::ParseIntError> = value.parse::<i64>();
            if let Err(_) = parse_result {
                return Err(format!("'{}' needs a whole number of minutes!", arg));
            }
            minutes = parse_result.ok();
        } else if arg.starts_with('-') {
            return Err(format!("Unrecognised argument or flag: {}", arg));
        } else {
            name_args.push(arg);
        }
    }
    return Ok((name_args, minutes));
}

fn add_past_break(now: &DateTime<Local>, break_name: String, minutes: i64, mut day: Day) {
    let break_result: Result<(), &str> = day.add_past_break(break_name, minutes, &now);
    if let Ok(_) = break_result {
        println!(
            "Added a break of {} minutes. Back to work at '{}'",
            minutes, &now
        );
        write_day(&day);

        if !day.has_ended() {
            day.end_day_at(&now, false)
                .expect("We should be able to end the day");
        }

        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
    } else {
        let msg = break_result.unwrap_err();
        eprintln!("{}", msg);
        exit(1);
    }
}

pub fn get_name_for_break(other_args: Vec<String>) -> Result<String, &'static str> {
    let default_break_name = get_config().get_default_break_task().to_owned();
    return match other_args.len() {
        0 => Ok(default_break_name),
        1 => Ok(other_args[0].to_owned()),
        _ => Err("'punch pause' should have at most one break name!"),
    };
}

pub fn resume(now: &DateTime<Local>, other_args: Vec<String>, mut day: Day) {
    let new_block_task_result: Result<String, String> =
        get_resume_task_from_args(other_args, day.clone());
    if let Err(msg) = new_block_task_result {
        eprintln!("{}", msg);
        exit(1);
    }

    let new_block_task: String = new_block_task_result.expect("We've precluded no arguments");
    let resume_result: Result<(), &str> = day.start_new_block(new_block_task, &now);
    if let Ok(_) = resume_result {
        println!("Back to work at '{}'", &now);
        write_day(&day);
        if !day.has_ended() {
            day.end_day_at(&now, false)
                .expect("We should be able to end the day");
        }

        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
    } else {
        let msg = resume_result.unwrap_err();
        eprintln!("{}", msg);
        exit(1);
    }
}

fn get_resume_task_from_args(other_args: Vec<String>, day: Day) -> Result<String, String> {
    return match other_args.len() {
        0 => Ok(day.get_task_name(-2)),
        1 => Ok(other_args[0].to_owned()),
        _ => Err("'punch resume' should have at most one argument!".to_string()),
    };
}

pub fn punch_back_in(now: &DateTime<Local>, other_args: Vec<String>, mut day: Day) {
    let new_block_task_result: Result<String, String> =
        get_restart_task_from_args(other_args, day.clone());
    if let Err(msg) = new_block_task_result {
        eprintln!("{}", msg);
        exit(1);
    }
    let new_block_task: String = new_block_task_result.expect("We've precluded no arguments");

    let default_break_name = get_config().get_default_break_task().to_owned();
    let restart_result: Result<i64, &str> =
        day.restart_day(default_break_name, new_block_task, &now);
    if let Ok(seconds_left_before) = restart_result {
        println!("Back to work at '{}'", &now);
        write_day(&day);
        if !day.has_ended() {
            day.end_day_at(&now, false)
                .expect("We should be able to end the day");
        }
        let mut config: Config = get_config();
        config.update_time_behind(-seconds_left_before);
        update_config(config);

        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
    } else {
        let msg = restart_result.unwrap_err();
        eprintln!("{}", msg);
        exit(1);
    }
}

fn get_restart_task_from_args(other_args: Vec<String>, day: Day) -> Result<String, String> {
    return match other_args.len() {
        0 => Ok(day.get_task_name(-1)),
        1 => Ok(other_args[0].to_owned()),
        _ => Err("'punch back-in' should have at most one argument!".to_string()),
    };
}

pub fn switch_to_new_task(now: &DateTime<Local>, mut day: Day, other_args: Vec<String>) {
    let new_block_task_result: Result<String, String> = get_new_task_block_from_args(other_args);
    if let Err(msg) = new_block_task_result {
        eprintln!("{}", msg);
        exit(1);
    }

    let new_block_task: String = new_block_task_result.expect("We've handled errors");
    let result: Result<(), &str> = day.start_new_block(new_block_task.to_owned(), &now);
    if let Ok(_) = result {
        println!("Now working on '{}' from '{}'", &new_block_task, &now);
        write_day(&day);
        if !day.has_ended() {
            day.end_day_at(&now, false)
                .expect("We should be able to end the day");
        }

        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
    } else {
        let msg = result.unwrap_err();
        eprintln!("{}", msg);
        exit(1);
    }
}

fn get_new_task_block_from_args(other_args: Vec<String>) -> Result<String, String> {
    return match other_args.len() {
        0 => Err("'punch task' needs a new task name!".to_string()),
        1 => Ok(other_args[0].to_owned()),
        _ => Err("'punch task' should have at most one argument!".to_string()),
    };
}

pub fn view_day(day: Day) {
    println!("Here's the day so far: \n");
    println!("{}", day.as_string());
}

pub fn view_past(other_args: Vec<String>) {
    let arg_result: Result<String, String> = parse_args_for_view_past(other_args);

    if let Err(msg) = arg_result {
        eprintln!("{}", msg);
        exit(1);
    } else if let Ok(date_str) = arg_result {
        if let Ok(day) = read_day_from_date_str(&date_str) {
            println!("Here is {}:\n", date_str);
            println!("{}", day.as_string());
        } else {
            eprintln!("'{}' does not have a day associated with it!", date_str);
        }
    }
}

fn parse_args_for_view_past(other_args: Vec<String>) -> Result<String, String> {
    return match other_args.len() {
        1 => Ok(other_args[0].to_owned()),
        _ => Err("'punch view-past' should have exactly one argument!".to_string()),
    };
}

pub fn edit_day(day: Day) {
    day.safe_edit_from_file();
}

pub fn add_summary_to_today(mut day: Day, other_args: Vec<String>) {
    if other_args.len() != 4 {
        println!(
            "'punch add-summary' takes exactly 4 arguments: category, project, task and summary."
        )
    } else {
        let (category, project, task, summary) = (
            other_args[0].to_string(),
            other_args[1].to_string(),
            other_args[2].to_string(),
            other_args[3].to_string(),
        );
        day.add_summary(category, project, task, summary);
        write_day(&day);
    }
}

pub fn view_config() {
    println!("Here's the current config: \n");
    let config: Config = get_config();
    println!("{}", config.as_string());
}

pub fn edit_config() {
    let config = get_config();
    config.safe_edit_from_file();
}

pub fn add_note_to_today(now: &DateTime<Local>, mut day: Day, other_args: Vec<String>) {
    if other_args.len() == 0 {
        eprintln!("'punch note' requires a msg argument!");
        exit(1);
    } else if other_args.len() > 1 {
        eprintln!(
            "'punch note' takes a single argument. Consider wrapping your message in quotes."
        );
        exit(1);
    } else {
        let msg: String = (&other_args[0]).to_string();
        day.add_note(now, &msg);
        write_day(&day);
        println!("New note '{}' added to today at '{}'.", msg, now);
    }
}

pub fn update_current_task_name(now: &DateTime<Local>, mut day: Day, other_args: Vec<String>) {
    let task_name_result: Result<String, String> = get_new_task_name_from_args(other_args);
    if let Err(msg) = task_name_result {
        eprintln!("{}", msg);
        exit(1);
    }
    let task_name = task_name_result.expect("Error already handled!");
    let change_task_result: Result<(), &str> = day.update_current_task_name(task_name.clone());

    if let Ok(_) = change_task_result {
        println!("Updated the current task to '{}'", &task_name);
        write_day(&day);
        if !day.has_ended() {
            day.end_day_at(&now, false)
                .expect("We should be able to end the day");
        }

        let summary_result = print_day_summary(&day, true);
        if let Err(err_msg) = summary_result {
            eprintln!("{}", err_msg);
            exit(1);
        }
    } else {
        let msg = change_task_result.unwrap_err();
        eprintln!("{}", msg);
        exit(1);
    }
}

fn get_new_task_name_from_args(other_args: Vec<String>) -> Result<String, String> {
    return match other_args.len() {
        0 => Err("'punch update-task' needs a new task name!".to_string()),
        1 => Ok(other_args[0].to_owned()),
        _ => Err("'punch update-task' should have at most one argument!".to_string()),
    };
}

fn update_time_behind(day: Day) -> Result<(), String> {
    if day.has_ended() {
        let mut config: Config = get_config();
        let time_left: i64 = day
            .get_time_left_secs()
            .expect("Day is over so we should have a time left!");
        config.update_time_behind(time_left);
        update_config(config);
        return Ok(());
    } else {
        return Err("Can't update time behind: The day isn't over yet".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    fn to_args(args: &[&str]) -> Vec<String> {
        return args.iter().map(|x: &&str| x.to_string()).collect();
    }

    #[test_case(&[], &[], None ; "no args")]
    #[test_case(&["Lunch"], &["Lunch"], None ; "just a name")]
    #[test_case(&["30"], &["30"], None ; "a number without the flag is a name")]
    #[test_case(&["-m", "30"], &[], Some(30) ; "short flag")]
    #[test_case(&["--minutes", "30"], &[], Some(30) ; "long flag")]
    #[test_case(&["Lunch", "-m", "30"], &["Lunch"], Some(30) ; "name before flag")]
    #[test_case(&["-m", "30", "Lunch"], &["Lunch"], Some(30) ; "name after flag")]
    fn test_parse_args_for_pause(args: &[&str], names: &[&str], minutes: Option<i64>) {
        let out = parse_args_for_pause(to_args(args)).unwrap();
        assert_eq!(out, (to_args(names), minutes));
    }

    #[test_case(&["-m"] ; "missing minutes")]
    #[test_case(&["-m", "abc"] ; "minutes not a number")]
    #[test_case(&["-m", "1.5"] ; "minutes not whole")]
    #[test_case(&["-m", "30", "--minutes", "20"] ; "flag given twice")]
    #[test_case(&["--minutes=30"] ; "unrecognised flag")]
    fn test_parse_args_for_pause_errors(args: &[&str]) {
        assert!(parse_args_for_pause(to_args(args)).is_err());
    }
}

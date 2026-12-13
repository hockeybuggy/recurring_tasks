use chrono::{DateTime, NaiveDate, TimeZone, Utc};

mod format_output;
mod process_task_file;
mod tasks;

use crate::tasks::Task;

pub fn run_from_task_file(source_path: &std::path::Path) -> Result<(String, String), String> {
    let (timezone, tasks) = crate::process_task_file::parse_toml_file(source_path)?;

    let now: DateTime<Utc> = Utc::now();
    Ok(tasks_for_day(
        &tasks,
        timezone,
        now.with_timezone(&timezone).date_naive(),
    ))
}

// Some zones change clocks at midnight, so local midnight can be skipped or repeated.
fn start_of_day(timezone: chrono_tz::Tz, date: NaiveDate) -> DateTime<chrono_tz::Tz> {
    let midnight = date.and_hms_opt(0, 0, 0).unwrap();
    (0..24 * 60)
        .find_map(|minutes| {
            timezone
                .from_local_datetime(&(midnight + chrono::Duration::minutes(minutes)))
                .earliest()
        })
        .unwrap()
}

fn tasks_for_day(tasks: &[Task], timezone: chrono_tz::Tz, date: NaiveDate) -> (String, String) {
    let local_datetime = start_of_day(timezone, date);
    let next_midnight = start_of_day(timezone, date.succ_opt().unwrap());
    let day = next_midnight - local_datetime;
    let upcoming = crate::tasks::get_tasks_occurring_within_duration(tasks, &local_datetime, &day);

    let message = crate::format_output::format_message(&upcoming, &local_datetime, &day);
    let subject = crate::format_output::format_subject(&upcoming, &local_datetime, &day);
    (subject, message)
}

#[cfg(test)]
mod recurring_task_tests {
    use super::tasks_for_day;
    use crate::tasks::Task;
    use chrono::NaiveDate;

    #[test]
    fn test_spring_forward_excludes_next_day_task() {
        let tasks = vec![Task {
            cron_expression: "0 30 0 9 3 * *".to_owned(),
            task_name: "Next day task".to_owned(),
        }];

        let (_, message) = tasks_for_day(
            &tasks,
            chrono_tz::America::Toronto,
            NaiveDate::from_ymd_opt(2020, 3, 8).unwrap(),
        );

        assert!(message.contains("There are no upcoming tasks."));
    }

    #[test]
    fn test_fall_back_includes_late_task() {
        let tasks = vec![Task {
            cron_expression: "0 30 23 1 11 * *".to_owned(),
            task_name: "Late task".to_owned(),
        }];

        let (_, message) = tasks_for_day(
            &tasks,
            chrono_tz::America::Toronto,
            NaiveDate::from_ymd_opt(2020, 11, 1).unwrap(),
        );

        assert!(message.contains(" - Late task\n"));
    }

    #[test]
    fn test_day_starting_in_a_dst_gap_starts_after_the_gap() {
        let tasks = vec![Task {
            cron_expression: "0 30 1 6 9 * *".to_owned(),
            task_name: "Early task".to_owned(),
        }];

        let (_, message) = tasks_for_day(
            &tasks,
            chrono_tz::America::Santiago,
            NaiveDate::from_ymd_opt(2020, 9, 6).unwrap(),
        );

        assert!(message.contains(" - 2020-09-06 01:00:00 -03:00\n"));
        assert!(message.contains(" - Early task\n"));
    }

    #[test]
    fn test_day_starting_with_a_repeated_midnight_starts_at_the_first() {
        let tasks = vec![Task {
            cron_expression: "0 30 0 1 11 * *".to_owned(),
            task_name: "Repeated task".to_owned(),
        }];

        let (_, message) = tasks_for_day(
            &tasks,
            chrono_tz::America::Havana,
            NaiveDate::from_ymd_opt(2020, 11, 1).unwrap(),
        );

        assert!(message.contains(" - 2020-11-01 00:00:00 -04:00\n"));
        assert!(message.contains(" - Repeated task\n"));
    }
}

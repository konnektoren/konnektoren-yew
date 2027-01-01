use jiff::SignedDuration;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct TimerProps {
    pub milliseconds: i64,
    #[prop_or_default]
    pub show_milliseconds: bool,
}

#[function_component(TimerComponent)]
pub fn timer_component(props: &TimerProps) -> Html {
    let duration = SignedDuration::from_millis(props.milliseconds);

    html! {
        <div class="timer">
            <div class="timer__icon">
                <i class="fa-solid fa-clock"></i>
            </div>
            <div class="timer__content">
                <h2 class="timer__title">{ "Timer" }</h2>
                <p class="timer__text">{ format_duration(duration, props.show_milliseconds) }</p>
            </div>
        </div>
    }
}

fn format_duration(duration: SignedDuration, show_milliseconds: bool) -> String {
    let milliseconds = duration.subsec_millis();
    let seconds = duration.as_secs() % 60;
    let minutes = duration.as_mins() % 60;
    let hours = duration.as_hours();

    if show_milliseconds {
        if hours > 0 {
            format!(
                "{:02}:{:02}:{:02}:{:03}",
                hours, minutes, seconds, milliseconds
            )
        } else {
            format!("{:02}:{:02}:{:03}", minutes, seconds, milliseconds)
        }
    } else if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{:02}:{:02}", minutes, seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations_with_optional_hours_and_milliseconds() {
        let short = SignedDuration::from_millis(65_042);
        assert_eq!(format_duration(short, false), "01:05");
        assert_eq!(format_duration(short, true), "01:05:042");
        let long = SignedDuration::from_millis(3_725_007);
        assert_eq!(format_duration(long, false), "01:02:05");
        assert_eq!(format_duration(long, true), "01:02:05:007");
    }
}

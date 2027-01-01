use std::time::Duration;

// SPDX-License-Identifier: GPL-3.0-only
use procfs::Uptime;
use cosmic::app::{Core, Task};
use cosmic::{Application, Element};
use cosmic::widget::{Row, Container, MouseArea};
use cosmic::iced::{time, Subscription, Alignment, Length};

#[derive(Default)]
pub struct UptimeIndicator {
    core: Core,
    uptime: String,
    short_uptime:String
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
}

impl Application for UptimeIndicator {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "cosmic-ext-applet-uptime-indicator";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let app = UptimeIndicator {
            core,
            uptime: calculate_uptime(),
            short_uptime: short_uptime(),
        };

        (app, Task::none())
    }


    fn view(&self) -> Element<'_, Self::Message> {
        let row = Row::new()
            .align_y(Alignment::Center)
            .push(self.core.applet.text(&self.short_uptime));

        let boxed = Container::new(row)
            .padding([0, self.core.applet.suggested_padding(true).0])
            .align_y(Alignment::Center)
            .height(Length::Fixed(
                self.core.applet.suggested_size(true).1 as f32
                    + 2.0 * self.core.applet.suggested_padding(true).1 as f32,
            ))
            .width(Length::Shrink);

        // Sem isto a janela do applet nao recebe o tamanho do conteudo no painel.
        self.core
            .applet
            .autosize_window(MouseArea::new(boxed).on_press(Message::Tick))
            .into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }

    fn update(&mut self, message: Message) -> Task<Self::Message> {
        match message {
            Message::Tick => {
                // recalcula e força o redraw
                self.uptime = calculate_uptime();
                self.short_uptime = short_uptime();
                Task::none()
            }
        }
    }
    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(60)).map(|_| Message::Tick)
    }

}


fn calculate_uptime() -> String {
    // Obtém o uptime do sistema
    if let Ok(uptime) = Uptime::new() {
        let seconds = uptime.uptime as u64; // `uptime` retorna um f64, convertendo para u64
        format!(
            "{}h {}m {}s",
            seconds / 3600,
            (seconds % 3600) / 60,
            seconds % 60
        )
    } else {
        "Failed to retrieve uptime".into()
    }
}

fn short_uptime() -> String {
    if let Ok(uptime) = Uptime::new() {
        let total_minutes = uptime.uptime as u64 / 60;
        let days = total_minutes / 1440;
        let hours = (total_minutes % 1440) / 60;
        format!("{}D{:02}h", days, hours)
    } else {
        "N/A".into()
    }
}
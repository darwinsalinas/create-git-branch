use iced::widget::text_input;
use iced::widget::{Column, button, column, text};
use iced::{Center, Fill};

#[derive(Default)]
struct Branch {
    git_user: String,
    branch_type: String,
    app_section: String,
    ticket_number: String,
    new_branch_name: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    GitUserChanged(String),
    BranchTypeChanged(String),
    AppSectionChanged(String),
    TicketNumberChanged(String),
    CreateBranch,
}

impl Branch {
    pub fn view(&self) -> Column<Message> {
        let git_user_input = text_input("", &self.git_user)
            .id("git_user")
            .on_input(Message::GitUserChanged)
            .padding(5)
            .size(18);

        let branch_type_input = text_input("", &self.branch_type)
            .id("branch_type")
            .on_input(Message::BranchTypeChanged)
            .padding(5)
            .size(18);

        let app_section_input = text_input("", &self.app_section)
            .id("app_section")
            .on_input(Message::AppSectionChanged)
            .padding(5)
            .size(18);

        let ticket_number_input = text_input("", &self.ticket_number)
            .id("ticket_number")
            .on_input(Message::TicketNumberChanged)
            .padding(5)
            .size(18);

        column![
            column![
                text("Create a new Git branch")
                    .width(Fill)
                    .size(22)
                    .align_x(Center)
                    .height(50),
                text("Git User:").size(18),
                git_user_input,
                text("").size(18),
                text("Branch Type:").size(18),
                branch_type_input,
                text("").size(18),
                text("App Section:").size(18),
                app_section_input,
                text("").size(18),
                text("Ticket Number:").size(18),
                ticket_number_input,
                text("").size(18),
                button("Create Branch")
                    .on_press(Message::CreateBranch)
                    .padding(10),
                text(&self.new_branch_name)
                    .width(Fill)
                    .size(24)
                    .align_x(Center)
                    .height(50),
            ]
            .max_width(500)
        ]
        .spacing(20)
        .width(Fill)
        .align_x(Center)
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::GitUserChanged(content) => {
                self.git_user = content;
            }
            Message::BranchTypeChanged(content) => {
                self.branch_type = content;
            }
            Message::AppSectionChanged(content) => {
                self.app_section = content;
            }
            Message::TicketNumberChanged(content) => {
                self.ticket_number = content;
            }
            Message::CreateBranch => {
                if !self.git_user.is_empty()
                    && !self.branch_type.is_empty()
                    && !self.app_section.is_empty()
                    && !self.ticket_number.is_empty()
                {
                    self.new_branch_name = format!(
                        "{}/{}/{}/WF-{}",
                        self.git_user.to_lowercase(),
                        self.branch_type.to_lowercase(),
                        self.app_section.to_lowercase(),
                        self.ticket_number
                    );
                }
            }
        }
    }
}

fn main() -> iced::Result {
    iced::run("Branch Creator", Branch::update, Branch::view)
}

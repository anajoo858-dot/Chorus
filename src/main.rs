use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bell, Compass, Hash, Headphones, Inbox, MessageCircle, Mic, MoreHorizontal,
    Paperclip, Plus, Search, Send, Settings, Smile, Users, Volume2,
};

const STYLE: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut active_channel = use_signal(|| "general".to_string());
    let mut draft = use_signal(String::new);
    let mut messages = use_signal(|| vec![
        ("Mira".to_string(), "Welcome to Chorus. This is your space to connect.".to_string(), "10:42".to_string()),
        ("Kai".to_string(), "The new layout is starting to feel clean.".to_string(), "10:44".to_string()),
        ("You".to_string(), "Rust-powered Chorus is taking shape.".to_string(), "10:45".to_string()),
    ]);
    let mut mobile_nav_open = use_signal(|| false);

    let channel_name = active_channel();

    rsx! {
        document::Link { rel: "stylesheet", href: STYLE }
        main { class: "app-shell",
            aside { class: if mobile_nav_open() { "server-rail mobile-open" } else { "server-rail" },
                div { class: "brand-mark", "c" }
                div { class: "rail-divider" }
                button { class: "server-icon active", title: "Chorus home", "C" }
                button { class: "server-icon", title: "Design room", "D" }
                button { class: "server-icon", title: "Gaming room", "G" }
                button { class: "server-add", title: "Add a space", Plus { size: 20 } }
                div { class: "rail-spacer" }
                button { class: "rail-action", title: "Explore", Compass { size: 19 } }
                button { class: "avatar avatar-you", title: "Your profile", "Y" }
            }

            aside { class: "channel-sidebar",
                div { class: "workspace-switcher",
                    div { class: "workspace-avatar", "C" }
                    div { class: "workspace-copy",
                        strong { "Chorus Community" }
                        span { "Your space" }
                    }
                    button { class: "icon-button", title: "Workspace options", MoreHorizontal { size: 18 } }
                }
                div { class: "sidebar-search",
                    Search { size: 16 }
                    input { placeholder: "Search anything", r#type: "search" }
                    span { "⌘ K" }
                }
                div { class: "sidebar-section",
                    div { class: "section-heading",
                        span { "YOUR CHANNELS" }
                        button { class: "tiny-icon", title: "Add channel", Plus { size: 15 } }
                    }
                    for channel in ["general", "introductions", "ideas", "showcase"] {
                        button {
                            class: if active_channel() == channel { "channel-item selected" } else { "channel-item" },
                            onclick: move |_| active_channel.set(channel.to_string()),
                            Hash { size: 16 }
                            span { "{channel}" }
                            if channel == "general" { span { class: "channel-dot" } }
                        }
                    }
                }
                div { class: "sidebar-section direct-section",
                    div { class: "section-heading",
                        span { "DIRECT MESSAGES" }
                        button { class: "tiny-icon", title: "New message", Plus { size: 15 } }
                    }
                    button { class: "dm-item",
                        span { class: "presence online" }
                        span { "Mira" }
                    }
                    button { class: "dm-item",
                        span { class: "presence away" }
                        span { "Kai" }
                    }
                }
                div { class: "profile-card",
                    div { class: "avatar avatar-you", "Y" }
                    div { class: "profile-copy",
                        strong { "You" }
                        span { "Online" }
                    }
                    button { class: "icon-button", title: "Settings", Settings { size: 17 } }
                    button { class: "icon-button", title: "Mute", Headphones { size: 17 } }
                }
            }

            section { class: "chat-panel",
                header { class: "topbar",
                    button { class: "mobile-menu icon-button", onclick: move |_| mobile_nav_open.set(!mobile_nav_open()), title: "Open navigation", Users { size: 19 } }
                    div { class: "channel-title",
                        Hash { size: 19 }
                        strong { "{channel_name}" }
                        span { class: "title-divider" }
                        span { "A place for good conversations." }
                    }
                    div { class: "topbar-actions",
                        button { class: "icon-button", title: "Notifications", Bell { size: 18 } }
                        button { class: "icon-button", title: "Inbox", Inbox { size: 18 } }
                        button { class: "icon-button", title: "Members", Users { size: 18 } }
                        button { class: "search-pill",
                            Search { size: 16 }
                            span { "Search" }
                            kbd { "⌘ K" }
                        }
                    }
                }

                div { class: "chat-content",
                    div { class: "welcome-block",
                        div { class: "welcome-icon", MessageCircle { size: 25 } }
                        div {
                            h1 { "Welcome to #{channel_name}" }
                            p { "This is the beginning of the conversation. Make yourself at home." }
                        }
                    }
                    div { class: "date-divider", span { "TODAY" } }
                    div { class: "message-list",
                        for (author, body, time) in messages().iter() {
                            article { class: "message",
                                div { class: if author == "You" { "message-avatar avatar-you" } else { "message-avatar avatar-other" },
                                    if author == "You" { "Y" } else if author == "Mira" { "M" } else { "K" }
                                }
                                div { class: "message-body",
                                    div { class: "message-meta",
                                        strong { "{author}" }
                                        time { "{time}" }
                                    }
                                    p { "{body}" }
                                }
                            }
                        }
                    }
                }

                footer { class: "composer-wrap",
                    div { class: "composer",
                        button { class: "composer-icon", title: "Attach a file", Paperclip { size: 19 } }
                        input {
                            value: "{draft}",
                            placeholder: "Message #{channel_name}",
                            oninput: move |event| draft.set(event.value())
                        }
                        button { class: "composer-icon", title: "Add emoji", Smile { size: 19 } }
                        button {
                            class: "send-button",
                            disabled: draft().trim().is_empty(),
                            onclick: move |_| {
                                let text = draft().trim().to_string();
                                if !text.is_empty() {
                                    messages.write().push(("You".to_string(), text, "now".to_string()));
                                    draft.set(String::new());
                                }
                            },
                            Send { size: 17 }
                        }
                    }
                    div { class: "composer-hint", "Be kind. Keep the conversation flowing." }
                }
            }

            aside { class: "members-sidebar",
                div { class: "members-heading",
                    strong { "Members" }
                    span { "08" }
                }
                div { class: "member-group-title", "ONLINE — 3" }
                div { class: "member-row",
                    div { class: "avatar avatar-mira", "M" }
                    div { class: "member-copy",
                        strong { "Mira" }
                        span { "Design lead" }
                    }
                    span { class: "presence online" }
                }
                div { class: "member-row",
                    div { class: "avatar avatar-kai", "K" }
                    div { class: "member-copy",
                        strong { "Kai" }
                        span { "Community" }
                    }
                    span { class: "presence online" }
                }
                div { class: "member-row",
                    div { class: "avatar avatar-you", "Y" }
                    div { class: "member-copy",
                        strong { "You" }
                        span { "Here now" }
                    }
                    span { class: "presence online" }
                }
                div { class: "member-group-title offline-title", "OFFLINE — 5" }
                div { class: "member-row muted-member",
                    div { class: "avatar avatar-lee", "L" }
                    div { class: "member-copy",
                        strong { "Lee" }
                        span { "Away" }
                    }
                }
                div { class: "member-row muted-member",
                    div { class: "avatar avatar-noa", "N" }
                    div { class: "member-copy",
                        strong { "Noa" }
                        span { "Offline" }
                    }
                }
                div { class: "voice-card",
                    div { class: "voice-card-top",
                        span { class: "voice-indicator" }
                        strong { "Voice lounge" }
                    }
                    p { "A quiet place to talk." }
                    div { class: "voice-actions",
                        button { title: "Join voice", Volume2 { size: 17 } }
                        button { title: "Microphone", Mic { size: 17 } }
                    }
                }
            }
        }
    }
}

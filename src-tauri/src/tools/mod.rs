pub mod tools {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Tool {
        pub id: String,
        pub name: String,
        pub description: String,
        pub category: ToolCategory,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum ToolCategory {
        Web,
        File,
        Browser,
        Video,
        Data,
        System,
    }

    pub fn get_available_tools() -> Vec<Tool> {
        vec![
            Tool {
                id: "web_search".to_string(),
                name: "Web Search".to_string(),
                description: "Search the web for information".to_string(),
                category: ToolCategory::Web,
            },
            Tool {
                id: "web_fetch".to_string(),
                name: "Web Fetch".to_string(),
                description: "Fetch content from a URL".to_string(),
                category: ToolCategory::Web,
            },
            Tool {
                id: "file_read".to_string(),
                name: "File Read".to_string(),
                description: "Read content from a file".to_string(),
                category: ToolCategory::File,
            },
            Tool {
                id: "file_write".to_string(),
                name: "File Write".to_string(),
                description: "Write content to a file".to_string(),
                category: ToolCategory::File,
            },
            Tool {
                id: "browser_navigate".to_string(),
                name: "Browser Navigate".to_string(),
                description: "Navigate to a URL in the browser".to_string(),
                category: ToolCategory::Browser,
            },
            Tool {
                id: "video_download".to_string(),
                name: "Video Download".to_string(),
                description: "Download a video from URL".to_string(),
                category: ToolCategory::Video,
            },
        ]
    }
}

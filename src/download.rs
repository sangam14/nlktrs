#[cfg(feature = "download-resources")]
mod download_impl {
    use std::path::{Path, PathBuf};
    use std::fs;
    use std::collections::HashMap;
    use serde::{Deserialize, Serialize};
    use crate::error::{NlktrsError, NlktrsResult};
    use reqwest;
    use dirs;

/// Resource information
#[cfg(feature = "download-resources")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub name: String,
    pub url: String,
    pub description: String,
    pub size: Option<u64>,
    pub checksum: Option<String>,
    pub dependencies: Vec<String>,
}

/// Download manager for NLP resources
#[cfg(feature = "download-resources")]
pub struct DownloadManager {
    resources: HashMap<String, Resource>,
    data_dir: PathBuf,
}

#[cfg(feature = "download-resources")]
impl DownloadManager {
    /// Create a new download manager
    pub fn new() -> NlktrsResult<Self> {
        let data_dir = Self::get_data_directory()?;
        fs::create_dir_all(&data_dir)?;
        
        Ok(Self {
            resources: HashMap::new(),
            data_dir,
        })
    }
    
    /// Get the data directory for storing resources
    pub fn get_data_directory() -> NlktrsResult<PathBuf> {
        #[cfg(feature = "download-resources")]
        {
            let home_dir = dirs::home_dir()
                .ok_or_else(|| NlktrsError::DownloadError("Could not find home directory".to_string()))?;
            
            Ok(home_dir.join(".nlktrs").join("data"))
        }
        #[cfg(not(feature = "download-resources"))]
        {
            Err(NlktrsError::DownloadError("Download feature not enabled".to_string()))
        }
    }
    
    /// Initialize with built-in resources
    pub fn with_builtin_resources() -> NlktrsResult<Self> {
        let mut manager = Self::new()?;
        manager.initialize_builtin_resources();
        Ok(manager)
    }
    
    /// Initialize built-in resources
    fn initialize_builtin_resources(&mut self) {
        let resources = vec![
            Resource {
                name: "stopwords".to_string(),
                url: "https://raw.githubusercontent.com/stopwords-iso/stopwords-en/master/stopwords-en.txt".to_string(),
                description: "English stop words".to_string(),
                size: None,
                checksum: None,
                dependencies: vec![],
            },
            Resource {
                name: "wordnet".to_string(),
                url: "https://wordnet.princeton.edu/wordnet/download/current-version/".to_string(),
                description: "WordNet lexical database".to_string(),
                size: None,
                checksum: None,
                dependencies: vec![],
            },
            Resource {
                name: "brown_corpus".to_string(),
                url: "https://www.nltk.org/nltk_data/packages/corpora/brown.zip".to_string(),
                description: "Brown Corpus for text classification".to_string(),
                size: None,
                checksum: None,
                dependencies: vec![],
            },
        ];
        
        for resource in resources {
            self.resources.insert(resource.name.clone(), resource);
        }
    }
    
    /// Add a custom resource
    pub fn add_resource(&mut self, resource: Resource) {
        self.resources.insert(resource.name.clone(), resource);
    }
    
    /// Download a resource
    pub async fn download(&self, resource_name: &str) -> NlktrsResult<PathBuf> {
        let resource = self.resources.get(resource_name)
            .ok_or_else(|| NlktrsError::DownloadError(format!("Resource '{}' not found", resource_name)))?;
        
        let resource_dir = self.data_dir.join(&resource.name);
        fs::create_dir_all(&resource_dir)?;
        
        let file_path = resource_dir.join(format!("{}.txt", resource.name));
        
        // Check if already downloaded
        if file_path.exists() {
            return Ok(file_path);
        }
        
        // Download the resource
        self.download_file(&resource.url, &file_path).await?;
        
        Ok(file_path)
    }
    
    /// Download a file from URL
    async fn download_file(&self, url: &str, file_path: &Path) -> NlktrsResult<()> {
        #[cfg(feature = "download-resources")]
        {
            let response = reqwest::get(url).await?;
            
            if !response.status().is_success() {
                return Err(NlktrsError::DownloadError(
                    format!("Failed to download from {}: {}", url, response.status())
                ));
            }
            
            let content = response.bytes().await?;
            fs::write(file_path, content)?;
            
            Ok(())
        }
        #[cfg(not(feature = "download-resources"))]
        {
            Err(NlktrsError::DownloadError("Download feature not enabled".to_string()))
        }
    }
    
    /// List available resources
    pub fn list_resources(&self) -> Vec<&Resource> {
        self.resources.values().collect()
    }
    
    /// Check if a resource is downloaded
    pub fn is_downloaded(&self, resource_name: &str) -> bool {
        let resource_dir = self.data_dir.join(resource_name);
        let file_path = resource_dir.join(format!("{}.txt", resource_name));
        file_path.exists()
    }
    
    /// Get the path to a downloaded resource
    pub fn get_resource_path(&self, resource_name: &str) -> Option<PathBuf> {
        if self.is_downloaded(resource_name) {
            let resource_dir = self.data_dir.join(resource_name);
            Some(resource_dir.join(format!("{}.txt", resource_name)))
        } else {
            None
        }
    }
    
    /// Remove a downloaded resource
    pub fn remove_resource(&self, resource_name: &str) -> NlktrsResult<()> {
        let resource_dir = self.data_dir.join(resource_name);
        if resource_dir.exists() {
            fs::remove_dir_all(resource_dir)?;
        }
        Ok(())
    }
    
    /// Get resource information
    pub fn get_resource_info(&self, resource_name: &str) -> Option<&Resource> {
        self.resources.get(resource_name)
    }
    
    /// Download all resources
    pub async fn download_all(&self) -> NlktrsResult<()> {
        for resource_name in self.resources.keys() {
            if !self.is_downloaded(resource_name) {
                self.download(resource_name).await?;
            }
        }
        Ok(())
    }
    
    /// Get download progress for a resource
    pub async fn get_download_progress(&self, resource_name: &str) -> Option<f64> {
        let resource = self.resources.get(resource_name)?;
        let resource_dir = self.data_dir.join(resource_name);
        let file_path = resource_dir.join(format!("{}.txt", resource.name));
        
        if file_path.exists() {
            Some(1.0) // Already downloaded
        } else {
            Some(0.0) // Not downloaded
        }
    }
}

/// Resource loader for different types of resources
#[cfg(feature = "download-resources")]
pub struct ResourceLoader;

#[cfg(feature = "download-resources")]
impl ResourceLoader {
    /// Load stop words from a file
    pub fn load_stop_words<P: AsRef<Path>>(path: P) -> NlktrsResult<Vec<String>> {
        let content = fs::read_to_string(path)?;
        let stop_words: Vec<String> = content.lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();
        Ok(stop_words)
    }
    
    /// Load word list from a file
    pub fn load_word_list<P: AsRef<Path>>(path: P) -> NlktrsResult<Vec<String>> {
        let content = fs::read_to_string(path)?;
        let words: Vec<String> = content.lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();
        Ok(words)
    }
    
    /// Load corpus from a directory
    pub fn load_corpus<P: AsRef<Path>>(path: P) -> NlktrsResult<Vec<String>> {
        let path = path.as_ref();
        let mut documents = Vec::new();
        
        if path.is_file() {
            let content = fs::read_to_string(path)?;
            documents.push(content);
        } else if path.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let file_path = entry.path();
                
                if file_path.is_file() {
                    if let Some(extension) = file_path.extension() {
                        if extension == "txt" || extension == "md" {
                            let content = fs::read_to_string(&file_path)?;
                            documents.push(content);
                        }
                    }
                }
            }
        }
        
        Ok(documents)
    }
}

/// Built-in resource manager
#[cfg(feature = "download-resources")]
pub struct BuiltinResources;

#[cfg(feature = "download-resources")]
impl BuiltinResources {
    /// Get English stop words
    pub fn get_english_stop_words() -> Vec<&'static str> {
        vec![
            "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
            "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does", "did",
            "will", "would", "could", "should", "may", "might", "must", "can", "this", "that", "these", "those",
            "i", "you", "he", "she", "it", "we", "they", "me", "him", "her", "us", "them",
            "my", "your", "his", "her", "its", "our", "their", "mine", "yours", "hers", "ours", "theirs",
            "what", "when", "where", "why", "how", "who", "which", "whom", "whose",
            "if", "then", "else", "than", "as", "so", "just", "only", "even", "still", "also", "very",
            "here", "there", "now", "then", "here", "there", "where", "why", "how", "all", "any", "both",
            "each", "few", "more", "most", "other", "some", "such", "no", "nor", "not", "too", "very",
        ]
    }
    
    /// Get common English words
    pub fn get_common_english_words() -> Vec<&'static str> {
        vec![
            "the", "be", "to", "of", "and", "a", "in", "that", "have", "i", "it", "for", "not", "on", "with",
            "he", "as", "you", "do", "at", "this", "but", "his", "by", "from", "they", "we", "say", "her",
            "she", "or", "an", "will", "my", "one", "all", "would", "there", "their", "what", "so", "up",
            "out", "if", "about", "who", "get", "which", "go", "me", "when", "make", "can", "like", "time",
            "no", "just", "him", "know", "take", "people", "into", "year", "your", "good", "some", "could",
            "them", "see", "other", "than", "then", "now", "look", "only", "come", "its", "over", "think",
            "also", "back", "after", "use", "two", "how", "our", "work", "first", "well", "way", "even",
            "new", "want", "because", "any", "these", "give", "day", "most", "us",
        ]
    }
    
    /// Get punctuation marks
    pub fn get_punctuation_marks() -> Vec<&'static str> {
        vec![
            ".", ",", "!", "?", ";", ":", "-", "_", "(", ")", "[", "]", "{", "}", "'", "\"", "`", "~",
            "@", "#", "$", "%", "^", "&", "*", "+", "=", "|", "\\", "/", "<", ">",
        ]
    }
}

} // Close download_impl module

#[cfg(all(test, feature = "download-resources"))]
mod tests {
    use super::*;

    #[test]
    fn test_download_manager_creation() {
        let manager = DownloadManager::new();
        assert!(manager.is_ok());
    }

    #[test]
    fn test_builtin_resources() {
        let stop_words = BuiltinResources::get_english_stop_words();
        assert!(stop_words.contains(&"the"));
        assert!(stop_words.contains(&"and"));
    }

    #[test]
    fn test_resource_loader() {
        // This test would require actual files, so we'll just test the function signature
        let _loader = ResourceLoader;
    }

    #[cfg(feature = "download-resources")]
    #[tokio::test]
    async fn test_download_manager_with_builtin() {
        let manager = DownloadManager::with_builtin_resources();
        assert!(manager.is_ok());
        
        if let Ok(manager) = manager {
            let resources = manager.list_resources();
            assert!(!resources.is_empty());
        }
    }
}

// Re-export types when feature is enabled
#[cfg(feature = "download-resources")]
pub use download_impl::*;

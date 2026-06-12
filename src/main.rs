// use rayon::prelude::*;
// use std::{
//     collections::{HashMap, HashSet},
//     env,
//     error::Error,
//     fmt,
//     fs,
//     path::{Path, PathBuf},
// };

// const MIN_LIKES: u64 = 4000;

// #[derive(Debug, Clone)]
// struct ProcessedPost {
//     page_name: String,
//     page_size: u64,
//     created_at: String,
//     message: String,
//     external_url: String,
//     link_url: String,
//     num_likes: u64,
//     num_comments: u64,
//     num_shares: u64,
// }

// #[derive(Debug, Clone)]
// struct FileOutcome {
//     posts: Vec<ProcessedPost>,
//     page_name: Option<String>,
//     file_label: String,
//     file_path: PathBuf,
//     skipped_no_photos: bool,
// }

// #[derive(Debug)]
// enum FileProcessingError {
//     PageNotInPagesCsv { page_name: String, file_label: String },
//     MultiplePageNames {
//         file_label: String,
//         first_page: String,
//         second_page: String,
//     },
// }

// impl fmt::Display for FileProcessingError {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         match self {
//             FileProcessingError::PageNotInPagesCsv { page_name, file_label } => write!(
//                 f,
//                 "Page '{}' referenced in file '{}' not found in pages.csv",
//                 page_name, file_label
//             ),
//             FileProcessingError::MultiplePageNames {
//                 file_label,
//                 first_page,
//                 second_page,
//             } => write!(
//                 f,
//                 "File '{}' contains multiple page names ('{}' and '{}')",
//                 file_label, first_page, second_page
//             ),
//         }
//     }
// }

// #[derive(Debug)]
// struct ProcessingError(String);

// impl fmt::Display for ProcessingError {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         write!(f, "{}", self.0)
//     }
// }
// impl Error for ProcessingError {}

// fn main() {
//     if let Err(err) = run() {
//         eprintln!("\x1b[31mError: {}\x1b[0m", err);
//         std::process::exit(1);
//     }
// }

// fn run() -> Result<(), Box<dyn Error>> {
//     let dir = env::args()
//         .nth(1)
//         .ok_or("Usage: fb_post_processor <folder_with_csvs>")?;
//     let dir = PathBuf::from(dir);
//     if !dir.is_dir() {
//         return Err(format!("Provided path '{}' is not a directory", dir.display()).into());
//     }

//     let pages_csv = dir.join("pages.csv");
//     if !pages_csv.exists() {
//         return Err(format!("Required file '{}' was not found", pages_csv.display()).into());
//     }
//     let pages_map = load_pages_map(&pages_csv)?;

//     let data_files: Vec<PathBuf> = fs::read_dir(&dir)?
//         .filter_map(|entry| entry.ok())
//         .map(|e| e.path())
//         .filter(|path| {
//             if !path.is_file() {
//                 return false;
//             }
//             if path
//                 .extension()
//                 .map(|ext| !ext.eq_ignore_ascii_case("csv"))
//                 .unwrap_or(true)
//             {
//                 return false;
//             }
//             match path.file_name().and_then(|n| n.to_str()) {
//                 Some("pages.csv")
//                 | Some("processed_posts.csv")
//                 | Some("processed_posts_by_likes.csv")
//                 | Some("processed_posts_by_comments.csv") => false,
//                 _ => true,
//             }
//         })
//         .collect();

//     if data_files.is_empty() {
//         return Err(Box::new(ProcessingError(format!(
//             "No CSV files (besides pages.csv) found in {}",
//             dir.display()
//         ))));
//     }

//     let raw_results: Vec<Result<FileOutcome, FileProcessingError>> = data_files
//         .par_iter()
//         .map(|path| process_data_file(path, &pages_map))
//         .collect();

//     let mut file_errors = Vec::new();
//     let mut file_outcomes = Vec::new();

//     for result in raw_results {
//         match result {
//             Ok(outcome) => file_outcomes.push(outcome),
//             Err(err) => file_errors.push(err),
//         }
//     }

//     if !file_errors.is_empty() {
//         let mut missing_refs = Vec::new();
//         let mut multiple_pages = Vec::new();

//         for error in file_errors {
//             match error {
//                 FileProcessingError::PageNotInPagesCsv { page_name, file_label } => {
//                     missing_refs.push(format!("  - {} (file: {})", page_name, file_label));
//                 }
//                 FileProcessingError::MultiplePageNames {
//                     file_label,
//                     first_page,
//                     second_page,
//                 } => multiple_pages.push(format!(
//                     "  - file '{}' contains both '{}' and '{}'",
//                     file_label, first_page, second_page
//                 )),
//             }
//         }

//         let mut messages = Vec::new();
//         if !missing_refs.is_empty() {
//             messages.push(format!(
//                 "Page(s) referenced in CSVs but missing from pages.csv:\n{}",
//                 missing_refs.join("\n")
//             ));
//         }
//         if !multiple_pages.is_empty() {
//             messages.push(format!(
//                 "CSV file(s) contain multiple page names:\n{}",
//                 multiple_pages.join("\n")
//             ));
//         }

//         return Err(Box::new(ProcessingError(messages.join("\n\n"))));
//     }

//     let (mut skipped_outcomes, mut processed_outcomes): (Vec<FileOutcome>, Vec<FileOutcome>) =
//         file_outcomes
//             .into_iter()
//             .partition(|outcome| outcome.skipped_no_photos);

//     let mut pages_to_files: HashMap<String, String> = HashMap::new();
//     let mut files_without_page_name = Vec::new();
//     let mut duplicate_pages = Vec::new();

//     for outcome in &processed_outcomes {
//         if let Some(page) = &outcome.page_name {
//             if let Some(existing_file) = pages_to_files.get(page) {
//                 duplicate_pages.push(format!(
//                     "  - Page '{}' found in both '{}' and '{}'",
//                     page, existing_file, outcome.file_label
//                 ));
//             } else {
//                 pages_to_files.insert(page.clone(), outcome.file_label.clone());
//             }
//         } else {
//             files_without_page_name.push(outcome.file_label.clone());
//         }
//     }

//     if !files_without_page_name.is_empty() {
//         return Err(Box::new(ProcessingError(format!(
//             "Could not determine page name for the following file(s): {}",
//             files_without_page_name.join(", ")
//         ))));
//     }

//     for outcome in &skipped_outcomes {
//         if let Some(page) = &outcome.page_name {
//             if let Some(existing_file) = pages_to_files.get(page) {
//                 duplicate_pages.push(format!(
//                     "  - Page '{}' found in both '{}' and '{}'",
//                     page, existing_file, outcome.file_label
//                 ));
//             } else {
//                 pages_to_files.insert(page.clone(), outcome.file_label.clone());
//             }
//         }
//     }

//     if !duplicate_pages.is_empty() {
//         return Err(Box::new(ProcessingError(format!(
//             "Multiple CSV files contain data for the same page:\n{}",
//             duplicate_pages.join("\n")
//         ))));
//     }

//     let missing_pages: Vec<String> = pages_map
//         .keys()
//         .filter(|page| !pages_to_files.contains_key(*page))
//         .cloned()
//         .collect();

//     if !missing_pages.is_empty() {
//         return Err(Box::new(ProcessingError(format!(
//             "No CSV data found for the following page(s) listed in pages.csv: {}",
//             missing_pages.join(", ")
//         ))));
//     }

//     let mut used_slugs: HashSet<String> = HashSet::new();
//     rename_outcomes(&mut processed_outcomes, &mut used_slugs)?;
//     rename_outcomes(&mut skipped_outcomes, &mut used_slugs)?;

//     if !skipped_outcomes.is_empty() {
//         println!(
//             "\x1b[33mSkipped the following CSV file(s) because they contain no photo posts:\x1b[0m"
//         );
//         for outcome in &skipped_outcomes {
//             println!("\x1b[33m  - {}\x1b[0m", outcome.file_label);
//         }
//     }

//     let mut all_posts_raw: Vec<ProcessedPost> = Vec::new();
//     let mut no_qualifying: Vec<(String, Option<u64>, String)> = Vec::new();

//     for outcome in processed_outcomes {
//         if outcome.posts.is_empty() {
//             let page_name = outcome.page_name.clone();
//             let page_display = page_name
//                 .clone()
//                 .unwrap_or_else(|| "Unknown page".to_string());
//             let page_size = page_name
//                 .as_ref()
//                 .and_then(|name| pages_map.get(name))
//                 .copied();
//             no_qualifying.push((page_display, page_size, outcome.file_label.clone()));
//         }
//         all_posts_raw.extend(outcome.posts);
//     }

//     let (all_posts, external_dup_count, link_dup_count) =
//         remove_url_duplicates(all_posts_raw);

//     println!(
//         "Removed {} duplicate external_url row(s) and {} duplicate link_url row(s).",
//         external_dup_count, link_dup_count
//     );

//     let mut posts_by_likes = all_posts.clone();
//     posts_by_likes.sort_by(|a, b| {
//         b.num_likes
//             .cmp(&a.num_likes)
//             .then_with(|| b.num_comments.cmp(&a.num_comments))
//     });

//     let mut posts_by_comments = all_posts.clone();
//     posts_by_comments.sort_by(|a, b| {
//         b.num_comments
//             .cmp(&a.num_comments)
//             .then_with(|| b.num_likes.cmp(&a.num_likes))
//     });

//     let likes_path = dir.join("processed_posts_by_likes.csv");
//     let comments_path = dir.join("processed_posts_by_comments.csv");

//     write_output_csv(&likes_path, &posts_by_likes)?;
//     write_output_csv(&comments_path, &posts_by_comments)?;

//     println!(
//         "Successfully wrote {} rows to {} and {}",
//         all_posts.len(),
//         likes_path.display(),
//         comments_path.display()
//     );

//     if !no_qualifying.is_empty() {
//         println!("Pages with no posts meeting the {MIN_LIKES} like minimum:");
//         for (page, size, file) in no_qualifying {
//             match size {
//                 Some(sz) => println!(
//                     "  - {} (page size: {}) (file: {})",
//                     page,
//                     humanize_number(sz),
//                     file
//                 ),
//                 None => println!("  - {} (page size: unknown) (file: {})", page, file),
//             }
//         }
//     }

//     Ok(())
// }

// fn remove_url_duplicates(
//     posts: Vec<ProcessedPost>,
// ) -> (Vec<ProcessedPost>, usize, usize) {
//     let mut seen_external = HashSet::new();
//     let mut seen_link = HashSet::new();
//     let mut external_dups = 0;
//     let mut link_dups = 0;
//     let mut unique_posts = Vec::with_capacity(posts.len());

//     for post in posts {
//         let mut duplicate = false;

//         if !post.external_url.is_empty() {
//             if !seen_external.insert(post.external_url.clone()) {
//                 external_dups += 1;
//                 duplicate = true;
//             }
//         }

//         if !post.link_url.is_empty() {
//             if !seen_link.insert(post.link_url.clone()) {
//                 link_dups += 1;
//                 duplicate = true;
//             }
//         }

//         if !duplicate {
//             unique_posts.push(post);
//         }
//     }

//     (unique_posts, external_dups, link_dups)
// }

// fn load_pages_map(path: &Path) -> Result<HashMap<String, u64>, Box<dyn Error>> {
//     let mut map = HashMap::new();
//     let mut reader = csv::ReaderBuilder::new().flexible(true).from_path(path)?;

//     for (idx, result) in reader.records().enumerate() {
//         let record = result?;
//         let page_name = record.get(0).map(str::trim).filter(|s| !s.is_empty());
//         let page_size = record.get(1).map(str::trim);

//         match (page_name, page_size) {
//             (Some(name), Some(size_str)) => {
//                 if let Ok(size) = size_str.replace(',', "").parse::<u64>() {
//                     map.insert(name.to_string(), size);
//                 } else {
//                     eprintln!(
//                         "Warning: Could not parse page size '{}' in {} (row {})",
//                         size_str,
//                         path.display(),
//                         idx + 1
//                     );
//                 }
//             }
//             _ => eprintln!(
//                 "Warning: Missing page name/size in {} (row {})",
//                 path.display(),
//                 idx + 1
//             ),
//         }
//     }
//     Ok(map)
// }

// fn process_data_file(
//     path: &Path,
//     pages_map: &HashMap<String, u64>,
// ) -> Result<FileOutcome, FileProcessingError> {
//     let file_path = path.to_path_buf();
//     let file_label = file_path
//         .file_name()
//         .and_then(|n| n.to_str())
//         .map(|s| s.to_string())
//         .unwrap_or_else(|| file_path.to_string_lossy().into_owned());

//     let mut associated_page: Option<String> = None;
//     let mut first_page_in_file: Option<String> = None;
//     let mut saw_photo = false;
//     let mut processed = Vec::new();

//     let reader_res = csv::ReaderBuilder::new()
//         .has_headers(true)
//         .flexible(true)
//         .from_path(path);

//     let mut reader = match reader_res {
//         Ok(rdr) => rdr,
//         Err(err) => {
//             eprintln!("Error opening {}: {}", path.display(), err);
//             return Ok(FileOutcome {
//                 posts: processed,
//                 page_name: associated_page,
//                 file_label,
//                 file_path,
//                 skipped_no_photos: false,
//             });
//         }
//     };

//     for (idx, record_res) in reader.records().enumerate() {
//         let record = match record_res {
//             Ok(r) => r,
//             Err(err) => {
//                 eprintln!("Error reading {} (row {}): {}", path.display(), idx + 2, err);
//                 continue;
//             }
//         };

//         let post_type = record.get(0).unwrap_or("").trim();
//         let page_name_raw = record.get(6).unwrap_or("").trim();

//         if !page_name_raw.is_empty() && first_page_in_file.is_none() {
//             first_page_in_file = Some(page_name_raw.to_string());
//         }

//         if !post_type.eq_ignore_ascii_case("photo") {
//             continue;
//         }
//         saw_photo = true;

//         if page_name_raw.is_empty() {
//             continue;
//         }

//         if let Some(existing) = &associated_page {
//             if existing != page_name_raw {
//                 return Err(FileProcessingError::MultiplePageNames {
//                     file_label,
//                     first_page: existing.clone(),
//                     second_page: page_name_raw.to_string(),
//                 });
//             }
//         } else {
//             associated_page = Some(page_name_raw.to_string());
//         }

//         let page_size = match pages_map.get(page_name_raw) {
//             Some(size) => *size,
//             None => {
//                 return Err(FileProcessingError::PageNotInPagesCsv {
//                     page_name: page_name_raw.to_string(),
//                     file_label,
//                 });
//             }
//         };

//         let num_likes = parse_u64(record.get(16));
//         if num_likes < MIN_LIKES {
//             continue;
//         }

//         let post = ProcessedPost {
//             page_name: page_name_raw.to_string(),
//             page_size,
//             created_at: record.get(7).unwrap_or("").trim().to_string(),
//             message: record.get(2).unwrap_or("").trim().to_string(),
//             external_url: record.get(3).unwrap_or("").trim().to_string(),
//             link_url: record.get(4).unwrap_or("").trim().to_string(),
//             num_likes,
//             num_comments: parse_u64(record.get(15)),
//             num_shares: parse_u64(record.get(17)),
//         };

//         processed.push(post);
//     }

//     if !saw_photo {
//         let page_for_skip = associated_page.clone().or(first_page_in_file);

//         if let Some(page_name) = &page_for_skip {
//             if !pages_map.contains_key(page_name) {
//                 return Err(FileProcessingError::PageNotInPagesCsv {
//                     page_name: page_name.clone(),
//                     file_label,
//                 });
//             }
//         }

//         return Ok(FileOutcome {
//             posts: Vec::new(),
//             page_name: page_for_skip,
//             file_label,
//             file_path,
//             skipped_no_photos: true,
//         });
//     }

//     Ok(FileOutcome {
//         posts: processed,
//         page_name: associated_page,
//         file_label,
//         file_path,
//         skipped_no_photos: false,
//     })
// }

// fn parse_u64(value: Option<&str>) -> u64 {
//     value
//         .map(|s| s.trim().replace(',', ""))
//         .filter(|s| !s.is_empty())
//         .and_then(|s| s.parse::<u64>().ok())
//         .unwrap_or(0)
// }

// fn write_output_csv(path: &Path, posts: &[ProcessedPost]) -> Result<(), Box<dyn Error>> {
//     let mut writer = csv::Writer::from_path(path)?;
//     writer.write_record([
//         "Page Name",
//         "Page Size",
//         "Created At",
//         "Message",
//         "External Url",
//         "Link Url",
//         "Num Likes",
//         "Num Comments",
//         "Num Shares",
//     ])?;

//     for post in posts {
//         writer.write_record([
//             post.page_name.as_str(),
//             &post.page_size.to_string(),
//             post.created_at.as_str(),
//             post.message.as_str(),
//             post.external_url.as_str(),
//             post.link_url.as_str(),
//             &post.num_likes.to_string(),
//             &post.num_comments.to_string(),
//             &post.num_shares.to_string(),
//         ])?;
//     }

//     writer.flush()?;
//     Ok(())
// }

// fn rename_outcomes(
//     outcomes: &mut [FileOutcome],
//     used_slugs: &mut HashSet<String>,
// ) -> Result<(), Box<dyn Error>> {
//     for outcome in outcomes.iter_mut() {
//         let Some(page_name) = &outcome.page_name else {
//             continue;
//         };

//         let base_slug = slugify_page_name(page_name);
//         let current_path = outcome.file_path.clone();
//         let parent = match current_path.parent() {
//             Some(p) => p,
//             None => continue,
//         };

//         let chosen_slug =
//             find_available_slug(page_name, &base_slug, parent, used_slugs, &current_path);
//         used_slugs.insert(chosen_slug.clone());
//         let new_name = format!("{}.csv", chosen_slug);

//         let current_name = current_path
//             .file_name()
//             .and_then(|n| n.to_str())
//             .unwrap_or("");

//         if current_name == new_name {
//             continue;
//         }

//         let new_path = parent.join(&new_name);
//         fs::rename(&current_path, &new_path)?;
//         outcome.file_path = new_path.clone();
//         outcome.file_label = new_name;
//     }
//     Ok(())
// }

// fn find_available_slug(
//     page_name: &str,
//     base_slug: &str,
//     dir: &Path,
//     used_slugs: &HashSet<String>,
//     current_path: &Path,
// ) -> String {
//     let mut slug = base_slug.to_string();

//     if slug_in_use(&slug, dir, used_slugs, current_path) {
//         if is_all_caps(page_name) {
//             let caps_version = format!("{}-caps", base_slug);
//             if !slug_in_use(&caps_version, dir, used_slugs, current_path) {
//                 slug = caps_version;
//             } else {
//                 slug = next_available_slug(base_slug, dir, used_slugs, current_path);
//             }
//         } else {
//             slug = next_available_slug(base_slug, dir, used_slugs, current_path);
//         }
//     }

//     slug
// }

// fn slug_in_use(
//     slug: &str,
//     dir: &Path,
//     used_slugs: &HashSet<String>,
//     current_path: &Path,
// ) -> bool {
//     if used_slugs.contains(slug) {
//         return true;
//     }

//     let candidate = dir.join(format!("{}.csv", slug));
//     if candidate == current_path {
//         return false;
//     }

//     candidate.exists()
// }

// fn next_available_slug(
//     base: &str,
//     dir: &Path,
//     used_slugs: &HashSet<String>,
//     current_path: &Path,
// ) -> String {
//     let mut counter = 2;
//     loop {
//         let candidate = format!("{}-{}", base, counter);
//         if !slug_in_use(&candidate, dir, used_slugs, current_path) {
//             return candidate;
//         }
//         counter += 1;
//     }
// }

// fn slugify_page_name(name: &str) -> String {
//     let mut slug = String::new();
//     let mut last_dash = false;

//     for ch in name.chars() {
//         let lc = ch.to_ascii_lowercase();

//         if lc == '\'' {
//             continue;
//         }

//         if lc.is_ascii_alphanumeric() {
//             slug.push(lc);
//             last_dash = false;
//         } else if lc.is_ascii_whitespace() || matches!(lc, '-' | '_' | '/' | '&' | '+') {
//             if !last_dash && !slug.is_empty() {
//                 slug.push('-');
//                 last_dash = true;
//             }
//         } else {
//             if !last_dash && !slug.is_empty() {
//                 slug.push('-');
//                 last_dash = true;
//             }
//         }
//     }

//     let trimmed = slug.trim_matches('-').to_string();
//     if trimmed.is_empty() {
//         "page".to_string()
//     } else {
//         trimmed
//     }
// }

// fn is_all_caps(name: &str) -> bool {
//     let mut has_letter = false;
//     for ch in name.chars() {
//         if ch.is_alphabetic() {
//             has_letter = true;
//             if !ch.is_uppercase() {
//                 return false;
//             }
//         }
//     }
//     has_letter
// }

// fn humanize_number(value: u64) -> String {
//     fn format_value(v: u64, divisor: u64, suffix: &str) -> String {
//         if v % divisor == 0 {
//             format!("{}{}", v / divisor, suffix)
//         } else {
//             let val = v as f64 / divisor as f64;
//             // Show one decimal place, trimming trailing ".0"
//             let mut s = format!("{:.1}", val);
//             if s.ends_with(".0") {
//                 s.truncate(s.len() - 2);
//             }
//             format!("{}{}", s, suffix)
//         }
//     }

//     if value >= 1_000_000_000 {
//         format_value(value, 1_000_000_000, "B")
//     } else if value >= 1_000_000 {
//         format_value(value, 1_000_000, "M")
//     } else if value >= 1_000 {
//         format_value(value, 1_000, "k")
//     } else {
//         value.to_string()
//     }
// }


// Changes made:
// 1. Added a `SortBy` enum and CLI flags `--likes` (default) / `--comments` to choose a **single** output sort mode.
// 2. Changed defaults:
//    - Default is now **by_likes + min_likes_1k**.
//    - If `--comments` is used and no threshold flag is provided, default becomes **by_comments + min_comments_1k**.
// 3. Threshold selection is now independent of sorting (“mix and match”):
//    - Example: `--comments --minlikes 5000` => sort by comments, filter by likes ≥ 5000.
// 4. The program now writes **one** output CSV whose filename encodes:
//    - media type (`photos`/`videos`)
//    - sort (`by_likes`/`by_comments`)
//    - threshold (`minlikes_...` or `mincomments_...`)
// 5. Added input cleaning so folder paths pasted with stray quotes/apostrophes (including trailing `'` or `"`) work.


use rayon::prelude::*;
use std::{
    collections::{HashMap, HashSet},
    env,
    error::Error,
    fmt,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const DEFAULT_THRESHOLD: u64 = 1_000;
const USAGE: &str = "Usage: fb_post_processor [--photo|--video] [--likes|--comments] [--minlikes <number> | --mincomments <number>] <folder_with_csvs>";

#[derive(Debug)]
struct Config {
    dir: PathBuf,
    content_filter: ContentFilter,
    sort_by: SortBy,
    threshold: Threshold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContentFilter {
    Photo,
    Video,
}

impl ContentFilter {
    fn matches(self, post_type: &str) -> bool {
        match self {
            ContentFilter::Photo => post_type.eq_ignore_ascii_case("photo"),
            ContentFilter::Video => post_type.eq_ignore_ascii_case("video"),
        }
    }

    fn description(self) -> &'static str {
        match self {
            ContentFilter::Photo => "photo",
            ContentFilter::Video => "video",
        }
    }

    fn plural(self) -> &'static str {
        match self {
            ContentFilter::Photo => "photos",
            ContentFilter::Video => "videos",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortBy {
    Likes,
    Comments,
}

impl SortBy {
    fn label(self) -> &'static str {
        match self {
            SortBy::Likes => "likes",
            SortBy::Comments => "comments",
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Threshold {
    Likes(u64),
    Comments(u64),
}

impl Threshold {
    fn passes(self, likes: u64, comments: u64) -> bool {
        match self {
            Threshold::Likes(min) => likes >= min,
            Threshold::Comments(min) => comments >= min,
        }
    }

    fn value(self) -> u64 {
        match self {
            Threshold::Likes(v) | Threshold::Comments(v) => v,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Threshold::Likes(_) => "minlikes",
            Threshold::Comments(_) => "mincomments",
        }
    }

    fn metric_name(self) -> &'static str {
        match self {
            Threshold::Likes(_) => "likes",
            Threshold::Comments(_) => "comments",
        }
    }
}

#[derive(Debug, Clone)]
struct ProcessedPost {
    page_name: String,
    page_size: u64,
    created_at: String,
    message: String,
    external_url: String,
    link_url: String,
    num_likes: u64,
    num_comments: u64,
    num_shares: u64,
}

#[derive(Debug, Clone)]
struct FileOutcome {
    posts: Vec<ProcessedPost>,
    page_name: Option<String>,
    file_label: String,
    file_path: PathBuf,
    skipped_no_matching_posts: bool,
}

#[derive(Debug)]
enum FileProcessingError {
    PageNotInPagesCsv { page_name: String, file_label: String },
    MultiplePageNames {
        file_label: String,
        first_page: String,
        second_page: String,
    },
}

impl fmt::Display for FileProcessingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileProcessingError::PageNotInPagesCsv { page_name, file_label } => write!(
                f,
                "Page '{}' referenced in file '{}' not found in pages.csv",
                page_name, file_label
            ),
            FileProcessingError::MultiplePageNames {
                file_label,
                first_page,
                second_page,
            } => write!(
                f,
                "File '{}' contains multiple page names ('{}' and '{}')",
                file_label, first_page, second_page
            ),
        }
    }
}

#[derive(Debug)]
struct ProcessingError(String);

impl fmt::Display for ProcessingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl Error for ProcessingError {}

fn main() {
    if let Err(err) = run() {
        eprintln!("\x1b[31mError: {}\x1b[0m", err);
        std::process::exit(1);
    }
}

/// Cleans common pasted-path artifacts:
/// - trims whitespace
/// - removes surrounding quotes (single or double)
/// - removes trailing quotes if only one side was pasted (e.g. `C:\path'` or `"C:\path"`)
fn clean_path_input(s: &str) -> &str {
    let trimmed = s.trim();

    if (trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2)
        || (trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2)
    {
        return &trimmed[1..trimmed.len() - 1];
    }

    trimmed
        .trim_start_matches(['"', '\''])
        .trim_end_matches(['"', '\''])
}

fn prompt_for_dir() -> Result<PathBuf, Box<dyn Error>> {
    print!("Enter the path to the folder with CSV files: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let cleaned = clean_path_input(&input);
    if cleaned.is_empty() {
        return Err("Folder path is required.".into());
    }
    Ok(PathBuf::from(cleaned))
}

fn parse_args() -> Result<Config, Box<dyn Error>> {
    let mut args = env::args().skip(1);

    let mut content_filter = ContentFilter::Photo; // default: photos
    let mut sort_by = SortBy::Likes; // default: by_likes
    let mut min_likes: Option<u64> = None;
    let mut min_comments: Option<u64> = None;
    let mut dir: Option<String> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--video" => content_filter = ContentFilter::Video,
            "--photo" => content_filter = ContentFilter::Photo,

            "--comments" => sort_by = SortBy::Comments,
            "--likes" => sort_by = SortBy::Likes,

            "--minlikes" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("--minlikes requires a value\n{USAGE}"))?;
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid value for --minlikes: '{}'", value))?;
                min_likes = Some(parsed);
            }
            "--mincomments" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("--mincomments requires a value\n{USAGE}"))?;
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid value for --mincomments: '{}'", value))?;
                min_comments = Some(parsed);
            }

            _ if arg.starts_with('-') => {
                return Err(format!("Unknown option '{}'\n{USAGE}", arg).into());
            }
            _ => {
                if dir.is_some() {
                    return Err(format!(
                        "Multiple directories provided ('{}' and '{}')\n{USAGE}",
                        dir.as_ref().unwrap(),
                        arg
                    )
                    .into());
                }
                dir = Some(arg);
            }
        }
    }

    if min_likes.is_some() && min_comments.is_some() {
        return Err("Use only one of --minlikes or --mincomments (not both).".into());
    }

    let dir_path = match dir {
        Some(path) => PathBuf::from(clean_path_input(&path)),
        None => prompt_for_dir()?,
    };

    // Default threshold depends on sort mode (as requested):
    // - default sort is by_likes => default threshold minlikes_1k
    // - if --comments => default threshold mincomments_1k
    let threshold = match (min_likes, min_comments) {
        (Some(v), None) => Threshold::Likes(v),
        (None, Some(v)) => Threshold::Comments(v),
        (None, None) => match sort_by {
            SortBy::Likes => Threshold::Likes(DEFAULT_THRESHOLD),
            SortBy::Comments => Threshold::Comments(DEFAULT_THRESHOLD),
        },
        (Some(_), Some(_)) => unreachable!(),
    };

    Ok(Config {
        dir: dir_path,
        content_filter,
        sort_by,
        threshold,
    })
}

fn is_reserved_output_file(name: &str) -> bool {
    matches!(
        name,
        "pages.csv"
            | "processed_posts.csv"
            | "processed_posts_by_likes.csv"
            | "processed_posts_by_comments.csv"
    ) || name.starts_with("photos_by_")
        || name.starts_with("videos_by_")
}

fn run() -> Result<(), Box<dyn Error>> {
    let Config {
        dir,
        content_filter,
        sort_by,
        threshold,
    } = parse_args()?;

    if !dir.is_dir() {
        return Err(format!("Provided path '{}' is not a directory", dir.display()).into());
    }

    let pages_csv = dir.join("pages.csv");
    if !pages_csv.exists() {
        return Err(format!("Required file '{}' was not found", pages_csv.display()).into());
    }
    let pages_map = load_pages_map(&pages_csv)?;

    let data_files: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|entry| entry.ok())
        .map(|e| e.path())
        .filter(|path| {
            if !path.is_file() {
                return false;
            }
            if path
                .extension()
                .map(|ext| !ext.eq_ignore_ascii_case("csv"))
                .unwrap_or(true)
            {
                return false;
            }
            match path.file_name().and_then(|n| n.to_str()) {
                Some(name) if is_reserved_output_file(name) => false,
                _ => true,
            }
        })
        .collect();

    if data_files.is_empty() {
        return Err(Box::new(ProcessingError(format!(
            "No CSV files (besides pages.csv) found in {}",
            dir.display()
        ))));
    }

    let raw_results: Vec<Result<FileOutcome, FileProcessingError>> = data_files
        .par_iter()
        .map(|path| process_data_file(path, &pages_map, content_filter, threshold))
        .collect();

    let mut file_errors = Vec::new();
    let mut file_outcomes = Vec::new();

    for result in raw_results {
        match result {
            Ok(outcome) => file_outcomes.push(outcome),
            Err(err) => file_errors.push(err),
        }
    }

    if !file_errors.is_empty() {
        let mut missing_refs = Vec::new();
        let mut multiple_pages = Vec::new();

        for error in file_errors {
            match error {
                FileProcessingError::PageNotInPagesCsv { page_name, file_label } => {
                    missing_refs.push(format!("  - {} (file: {})", page_name, file_label));
                }
                FileProcessingError::MultiplePageNames {
                    file_label,
                    first_page,
                    second_page,
                } => multiple_pages.push(format!(
                    "  - file '{}' contains both '{}' and '{}'",
                    file_label, first_page, second_page
                )),
            }
        }

        let mut messages = Vec::new();
        if !missing_refs.is_empty() {
            messages.push(format!(
                "Page(s) referenced in CSVs but missing from pages.csv:\n{}",
                missing_refs.join("\n")
            ));
        }
        if !multiple_pages.is_empty() {
            messages.push(format!(
                "CSV file(s) contain multiple page names:\n{}",
                multiple_pages.join("\n")
            ));
        }

        return Err(Box::new(ProcessingError(messages.join("\n\n"))));
    }

    let (mut skipped_outcomes, mut processed_outcomes): (Vec<FileOutcome>, Vec<FileOutcome>) =
        file_outcomes
            .into_iter()
            .partition(|outcome| outcome.skipped_no_matching_posts);

    let mut pages_to_files: HashMap<String, String> = HashMap::new();
    let mut files_without_page_name = Vec::new();
    let mut duplicate_pages = Vec::new();

    for outcome in &processed_outcomes {
        if let Some(page) = &outcome.page_name {
            if let Some(existing_file) = pages_to_files.get(page) {
                duplicate_pages.push(format!(
                    "  - Page '{}' found in both '{}' and '{}'",
                    page, existing_file, outcome.file_label
                ));
            } else {
                pages_to_files.insert(page.clone(), outcome.file_label.clone());
            }
        } else {
            files_without_page_name.push(outcome.file_label.clone());
        }
    }

    if !files_without_page_name.is_empty() {
        return Err(Box::new(ProcessingError(format!(
            "Could not determine page name for the following file(s): {}",
            files_without_page_name.join(", ")
        ))));
    }

    for outcome in &skipped_outcomes {
        if let Some(page) = &outcome.page_name {
            if let Some(existing_file) = pages_to_files.get(page) {
                duplicate_pages.push(format!(
                    "  - Page '{}' found in both '{}' and '{}'",
                    page, existing_file, outcome.file_label
                ));
            } else {
                pages_to_files.insert(page.clone(), outcome.file_label.clone());
            }
        }
    }

    if !duplicate_pages.is_empty() {
        return Err(Box::new(ProcessingError(format!(
            "Multiple CSV files contain data for the same page:\n{}",
            duplicate_pages.join("\n")
        ))));
    }

    let missing_pages: Vec<String> = pages_map
        .keys()
        .filter(|page| !pages_to_files.contains_key(*page))
        .cloned()
        .collect();

    if !missing_pages.is_empty() {
        return Err(Box::new(ProcessingError(format!(
            "No CSV data found for the following page(s) listed in pages.csv: {}",
            missing_pages.join(", ")
        ))));
    }

    let mut used_slugs: HashSet<String> = HashSet::new();
    rename_outcomes(&mut processed_outcomes, &mut used_slugs)?;
    rename_outcomes(&mut skipped_outcomes, &mut used_slugs)?;

    if !skipped_outcomes.is_empty() {
        println!(
            "\x1b[33mSkipped the following CSV file(s) because they contain no {} posts:\x1b[0m",
            content_filter.description()
        );
        for outcome in &skipped_outcomes {
            println!("\x1b[33m  - {}\x1b[0m", outcome.file_label);
        }
    }

    let mut all_posts_raw: Vec<ProcessedPost> = Vec::new();
    let mut no_qualifying: Vec<(String, Option<u64>, String)> = Vec::new();

    for outcome in processed_outcomes {
        if outcome.posts.is_empty() {
            let page_name = outcome.page_name.clone();
            let page_display = page_name
                .clone()
                .unwrap_or_else(|| "Unknown page".to_string());
            let page_size = page_name
                .as_ref()
                .and_then(|name| pages_map.get(name))
                .copied();
            no_qualifying.push((page_display, page_size, outcome.file_label.clone()));
        }
        all_posts_raw.extend(outcome.posts);
    }

    let (all_posts, external_dup_count, link_dup_count) = remove_url_duplicates(all_posts_raw);

    println!(
        "Removed {} duplicate external_url row(s) and {} duplicate link_url row(s).",
        external_dup_count, link_dup_count
    );

    let mut sorted = all_posts.clone();
    match sort_by {
        SortBy::Likes => {
            sorted.sort_by(|a, b| {
                b.num_likes
                    .cmp(&a.num_likes)
                    .then_with(|| b.num_comments.cmp(&a.num_comments))
            });
        }
        SortBy::Comments => {
            sorted.sort_by(|a, b| {
                b.num_comments
                    .cmp(&a.num_comments)
                    .then_with(|| b.num_likes.cmp(&a.num_likes))
            });
        }
    }

    let content_prefix = content_filter.plural();
    let threshold_label = threshold.label();
    let threshold_token = humanize_number(threshold.value()).to_lowercase();

    let output_filename = format!(
        "{}_by_{}_{}_{}.csv",
        content_prefix,
        sort_by.label(),
        threshold_label,
        threshold_token
    );

    let output_path = dir.join(&output_filename);
    write_output_csv(&output_path, &sorted)?;

    println!(
        "Successfully wrote {} rows to {}",
        sorted.len(),
        output_path.display()
    );

    if !no_qualifying.is_empty() {
        println!(
            "Pages with no posts meeting the {} {} minimum:",
            humanize_number(threshold.value()),
            threshold.metric_name()
        );
        for (page, size, file) in no_qualifying {
            match size {
                Some(sz) => println!(
                    "  - {} (page size: {}) (file: {})",
                    page,
                    humanize_number(sz),
                    file
                ),
                None => println!("  - {} (page size: unknown) (file: {})", page, file),
            }
        }
    }

    Ok(())
}

fn remove_url_duplicates(posts: Vec<ProcessedPost>) -> (Vec<ProcessedPost>, usize, usize) {
    let mut seen_external = HashSet::new();
    let mut seen_link = HashSet::new();
    let mut external_dups = 0;
    let mut link_dups = 0;
    let mut unique_posts = Vec::with_capacity(posts.len());

    for post in posts {
        let mut duplicate = false;

        if !post.external_url.is_empty() {
            if !seen_external.insert(post.external_url.clone()) {
                external_dups += 1;
                duplicate = true;
            }
        }

        if !post.link_url.is_empty() {
            if !seen_link.insert(post.link_url.clone()) {
                link_dups += 1;
                duplicate = true;
            }
        }

        if !duplicate {
            unique_posts.push(post);
        }
    }

    (unique_posts, external_dups, link_dups)
}

fn load_pages_map(path: &Path) -> Result<HashMap<String, u64>, Box<dyn Error>> {
    let mut map = HashMap::new();
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_path(path)?;

    for (idx, result) in reader.records().enumerate() {
        let record = result?;
        let page_name = record.get(0).map(str::trim).filter(|s| !s.is_empty());
        let page_size = record.get(1).map(str::trim);

        match (page_name, page_size) {
            (Some(name), Some(size_str)) => {
                if let Ok(size) = size_str.replace(',', "").parse::<u64>() {
                    map.insert(name.to_string(), size);
                } else {
                    eprintln!(
                        "Warning: Could not parse page size '{}' in {} (row {})",
                        size_str,
                        path.display(),
                        idx + 1
                    );
                }
            }
            _ => eprintln!(
                "Warning: Missing page name/size in {} (row {})",
                path.display(),
                idx + 1
            ),
        }
    }
    Ok(map)
}

fn process_data_file(
    path: &Path,
    pages_map: &HashMap<String, u64>,
    content_filter: ContentFilter,
    threshold: Threshold,
) -> Result<FileOutcome, FileProcessingError> {
    let file_path = path.to_path_buf();
    let file_label = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| file_path.to_string_lossy().into_owned());

    let mut associated_page: Option<String> = None;
    let mut first_page_in_file: Option<String> = None;
    let mut saw_matching_type = false;
    let mut processed = Vec::new();

    let reader_res = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(path);

    let mut reader = match reader_res {
        Ok(rdr) => rdr,
        Err(err) => {
            eprintln!("Error opening {}: {}", path.display(), err);
            return Ok(FileOutcome {
                posts: processed,
                page_name: associated_page,
                file_label,
                file_path,
                skipped_no_matching_posts: false,
            });
        }
    };

    for (idx, record_res) in reader.records().enumerate() {
        let record = match record_res {
            Ok(r) => r,
            Err(err) => {
                eprintln!("Error reading {} (row {}): {}", path.display(), idx + 2, err);
                continue;
            }
        };

        let post_type = record.get(0).unwrap_or("").trim();
        let page_name_raw = record.get(6).unwrap_or("").trim();

        if !page_name_raw.is_empty() && first_page_in_file.is_none() {
            first_page_in_file = Some(page_name_raw.to_string());
        }

        if !content_filter.matches(post_type) {
            continue;
        }
        saw_matching_type = true;

        if page_name_raw.is_empty() {
            continue;
        }

        if let Some(existing) = &associated_page {
            if existing != page_name_raw {
                return Err(FileProcessingError::MultiplePageNames {
                    file_label,
                    first_page: existing.clone(),
                    second_page: page_name_raw.to_string(),
                });
            }
        } else {
            associated_page = Some(page_name_raw.to_string());
        }

        let page_size = match pages_map.get(page_name_raw) {
            Some(size) => *size,
            None => {
                return Err(FileProcessingError::PageNotInPagesCsv {
                    page_name: page_name_raw.to_string(),
                    file_label,
                });
            }
        };

        let num_likes = parse_u64(record.get(16));
        let num_comments = parse_u64(record.get(15));

        if !threshold.passes(num_likes, num_comments) {
            continue;
        }

        let post = ProcessedPost {
            page_name: page_name_raw.to_string(),
            page_size,
            created_at: record.get(7).unwrap_or("").trim().to_string(),
            message: record.get(2).unwrap_or("").trim().to_string(),
            external_url: record.get(3).unwrap_or("").trim().to_string(),
            link_url: record.get(4).unwrap_or("").trim().to_string(),
            num_likes,
            num_comments,
            num_shares: parse_u64(record.get(17)),
        };

        processed.push(post);
    }

    if !saw_matching_type {
        let page_for_skip = associated_page.clone().or(first_page_in_file);

        if let Some(page_name) = &page_for_skip {
            if !pages_map.contains_key(page_name) {
                return Err(FileProcessingError::PageNotInPagesCsv {
                    page_name: page_name.clone(),
                    file_label,
                });
            }
        }

        return Ok(FileOutcome {
            posts: Vec::new(),
            page_name: page_for_skip,
            file_label,
            file_path,
            skipped_no_matching_posts: true,
        });
    }

    Ok(FileOutcome {
        posts: processed,
        page_name: associated_page,
        file_label,
        file_path,
        skipped_no_matching_posts: false,
    })
}

fn parse_u64(value: Option<&str>) -> u64 {
    value
        .map(|s| s.trim().replace(',', ""))
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
}

fn write_output_csv(path: &Path, posts: &[ProcessedPost]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "Page Name",
        "Page Size",
        "Created At",
        "Message",
        "External Url",
        "Link Url",
        "Num Likes",
        "Num Comments",
        "Num Shares",
    ])?;

    for post in posts {
        writer.write_record([
            post.page_name.as_str(),
            &post.page_size.to_string(),
            post.created_at.as_str(),
            post.message.as_str(),
            post.external_url.as_str(),
            post.link_url.as_str(),
            &post.num_likes.to_string(),
            &post.num_comments.to_string(),
            &post.num_shares.to_string(),
        ])?;
    }

    writer.flush()?;
    Ok(())
}

fn rename_outcomes(
    outcomes: &mut [FileOutcome],
    used_slugs: &mut HashSet<String>,
) -> Result<(), Box<dyn Error>> {
    for outcome in outcomes.iter_mut() {
        let Some(page_name) = &outcome.page_name else {
            continue;
        };

        let base_slug = slugify_page_name(page_name);
        let current_path = outcome.file_path.clone();
        let parent = match current_path.parent() {
            Some(p) => p,
            None => continue,
        };

        let chosen_slug =
            find_available_slug(page_name, &base_slug, parent, used_slugs, &current_path);
        used_slugs.insert(chosen_slug.clone());
        let new_name = format!("{}.csv", chosen_slug);

        let current_name = current_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        if current_name == new_name {
            continue;
        }

        let new_path = parent.join(&new_name);
        fs::rename(&current_path, &new_path)?;
        outcome.file_path = new_path;
        outcome.file_label = new_name;
    }
    Ok(())
}

fn find_available_slug(
    page_name: &str,
    base_slug: &str,
    dir: &Path,
    used_slugs: &HashSet<String>,
    current_path: &Path,
) -> String {
    let mut slug = base_slug.to_string();

    if slug_in_use(&slug, dir, used_slugs, current_path) {
        if is_all_caps(page_name) {
            let caps_version = format!("{}-caps", base_slug);
            if !slug_in_use(&caps_version, dir, used_slugs, current_path) {
                slug = caps_version;
            } else {
                slug = next_available_slug(base_slug, dir, used_slugs, current_path);
            }
        } else {
            slug = next_available_slug(base_slug, dir, used_slugs, current_path);
        }
    }

    slug
}

fn slug_in_use(
    slug: &str,
    dir: &Path,
    used_slugs: &HashSet<String>,
    current_path: &Path,
) -> bool {
    if used_slugs.contains(slug) {
        return true;
    }

    let candidate = dir.join(format!("{}.csv", slug));
    if candidate == current_path {
        return false;
    }

    candidate.exists()
}

fn next_available_slug(
    base: &str,
    dir: &Path,
    used_slugs: &HashSet<String>,
    current_path: &Path,
) -> String {
    let mut counter = 2;
    loop {
        let candidate = format!("{}-{}", base, counter);
        if !slug_in_use(&candidate, dir, used_slugs, current_path) {
            return candidate;
        }
        counter += 1;
    }
}

fn slugify_page_name(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;

    for ch in name.chars() {
        let lc = ch.to_ascii_lowercase();

        if lc == '\'' {
            continue;
        }

        if lc.is_ascii_alphanumeric() {
            slug.push(lc);
            last_dash = false;
        } else if lc.is_ascii_whitespace() || matches!(lc, '-' | '_' | '/' | '&' | '+') {
            if !last_dash && !slug.is_empty() {
                slug.push('-');
                last_dash = true;
            }
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }

    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "page".to_string()
    } else {
        trimmed
    }
}

fn is_all_caps(name: &str) -> bool {
    let mut has_letter = false;
    for ch in name.chars() {
        if ch.is_alphabetic() {
            has_letter = true;
            if !ch.is_uppercase() {
                return false;
            }
        }
    }
    has_letter
}

fn humanize_number(value: u64) -> String {
    fn format_value(v: u64, divisor: u64, suffix: &str) -> String {
        if v % divisor == 0 {
            format!("{}{}", v / divisor, suffix)
        } else {
            let val = v as f64 / divisor as f64;
            let mut s = format!("{:.1}", val);
            if s.ends_with(".0") {
                s.truncate(s.len() - 2);
            }
            format!("{}{}", s, suffix)
        }
    }

    if value >= 1_000_000_000 {
        format_value(value, 1_000_000_000, "B")
    } else if value >= 1_000_000 {
        format_value(value, 1_000_000, "M")
    } else if value >= 1_000 {
        format_value(value, 1_000, "k")
    } else {
        value.to_string()
    }
}
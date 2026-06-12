# Merge Facebook Post CSVs

A Rust CLI (`fb_post_processor`) that merges per-page Facebook post export CSVs
into a single ranked, deduplicated report.

## What it does

Given a folder containing one CSV export per Facebook page plus a `pages.csv`
mapping page names to follower counts, the tool:

1. **Validates** every post CSV against `pages.csv` — each file's page name
   (column 0 of the data) must appear in `pages.csv` and must be consistent
   throughout the file. Files with no matching page, multiple page names, or
   no entry in `pages.csv` are reported and skipped.
2. **Filters** posts by content type (`--photo` or `--video`, matched against
   the post-type column) and by a performance threshold — either a minimum
   number of likes (`--minlikes <n>`) or comments (`--mincomments <n>`).
3. **Deduplicates** posts by their external URL and link URL separately, so the
   same post shared across pages only appears once.
4. **Sorts** the combined results by likes-then-comments (or
   comments-then-likes, depending on `--likes`/`--comments`), descending.
5. **Writes** a single combined CSV with columns: Page Name, Page Size, Created
   At, Message, External Url, Link Url, Num Likes, Num Comments, Num Shares.
6. Prints a summary of which pages had no posts meeting the threshold.

The output filename encodes the filter settings, e.g.
`photos_by_likes_minlikes_1k.csv` or `videos_by_comments_mincomments_500.csv`.

## Usage

```bash
fb_post_processor [--photo|--video] [--likes|--comments] \
  [--minlikes <number> | --mincomments <number>] <folder_with_csvs>
```

- Defaults: `--photo`, sorted by `--likes`, threshold of 1,000 (likes or
  comments, matching whichever sort you chose).
- `--minlikes` and `--mincomments` are mutually exclusive.
- If no folder is given on the command line, you'll be prompted for one
  interactively.

### Example

```bash
fb_post_processor --video --comments --mincomments 250 ./exports
```

This processes every CSV in `./exports`, keeps only video posts with 250+
comments, deduplicates, sorts by comments (then likes), and writes
`videos_by_comments_mincomments_250.csv`.

## Tech stack

Rust, `csv`, `rayon`, `serde`.

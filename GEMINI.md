# LAN Cinema Project Context

## Project Overview
**LAN Cinema** is a self-hosted media server solution designed to browse and play local video files on devices within the same local network (LAN). It creates a "Poster Wall" interface for a more polished user experience than a standard file directory listing.

The project consists of two main components:
1.  **Scanner (`scanner/`):** A Rust-based CLI tool intended to scan directories for video files and generate a JSON manifest (`movies.json`).
2.  **Web Frontend (`web/`):** A Vue 3 + TypeScript Single Page Application (SPA) that reads the manifest and provides the user interface for browsing folders and playing videos.

**Intended Workflow:**
1.  Users run the `scanner` to index their video library.
2.  The `scanner` produces a `movies.json` file.
3.  A file server (e.g., `miniserve`) serves the built frontend assets, the `movies.json`, and the actual video files/posters.

## Directory Structure

*   **`scanner/`**: Rust source code for the indexing tool.
    *   `src/main.rs`: Main entry point. Scans current directory for `.mp4`, `.mkv`, `.avi`, `.mov`.
*   **`web/`**: Frontend application.
    *   `src/App.vue`: Main UI logic (Folder navigation, Video Player).
    *   `src/types.ts`: TypeScript definitions for the data contract.
*   **`videos/`**: Contains sample video files for testing.

## Building and Running

### Scanner (Rust)
*   **Prerequisites:** Rust toolchain (`cargo`).
*   **Build:**
    ```bash
    cd scanner
    cargo build --release
    ```
*   **Run:**
    ```bash
    cd scanner
    cargo run
    ```
    *   *Note:* Currently, the scanner is hardcoded to scan the current working directory (`.`).

### Web Frontend (Vue/Vite)
*   **Prerequisites:** Node.js, npm.
*   **Setup:**
    ```bash
    cd web
    npm install
    ```
*   **Development Server:**
    ```bash
    npm run dev
    ```
*   **Build for Production:**
    ```bash
    npm run build
    ```
    *   Output will be in `web/dist/`.

## Development Conventions & Known Issues

### Data Contract Discrepancy (Critical)
There is currently a **mismatch** between the scanner's output and the frontend's expectations:

1.  **Frontend (`web/src/types.ts`):** Expects a recursive tree structure with strict typing:
    ```typescript
    export interface Movie {
        type: 'movie';  // Required
        title: string;
        file: string;
        poster: string;
    }
    export interface Folder {
        type: 'folder'; // Required
        name: string;
        children: (Movie | Folder)[];
    }
    ```
2.  **Scanner (`scanner/src/main.rs`):** Currently outputs a flat array of objects **missing the `type` field**:
    ```rust
    struct Movie {
        title: String,
        file: String,
        poster: String,
        // Missing "type" field
    }
    ```

**Action Item:** Any work on the scanner must involve updating the struct to include the `type` field and potentially implementing recursive directory scanning to match the frontend's folder support. Alternatively, the frontend could be simplified to accept a flat list.

### Frontend Style
*   **Framework:** Vue 3 (Composition API with `<script setup>`).
*   **Styling:** Scoped CSS within Vue components. No CSS framework (e.g., Tailwind) is currently used; styles are raw CSS.
*   **Navigation:** State-based "breadcrumb" navigation. No Vue Router.

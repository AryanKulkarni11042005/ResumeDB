# ResumeDB

ResumeDB is a free desktop app for macOS, Linux and Windows that stores your resumes along with metadata (company, role and what each resume contains) and lets you search them to find the best match for a job. Search uses TF-IDF and GloVe word embeddings with cosine similarity, and everything runs offline. Only resumes that contain real text (PDF or TXT) are supported; scanned or image-only PDFs are rejected.

Download the installer for your system from the Releases page: https://github.com/AryanKulkarni11042005/ResumeDB/releases

On macOS, open the `.dmg` and drag ResumeDB into Applications. The app is not code-signed, so the first time you open it, right-click the app and choose Open, or run `xattr -cr /Applications/ResumeDB.app` in Terminal.

On Windows, run the `.exe` installer. If SmartScreen shows a warning, click "More info" and then "Run anyway".

On Linux, install the `.deb` with `sudo apt install ./ResumeDB_*.deb`, or use the AppImage with `chmod +x ResumeDB_*.AppImage` and then run it.

When you open the app for the first time, it asks you to choose a folder where your resumes will be stored. To add a resume, choose a PDF or TXT file, enter the company, role and what the resume contains, then save it. The file is copied into your folder and named `Company_Role_ID.pdf`. To search, type what you are looking for, such as `rust backend docker`; the best matching resume is shown first, and you can open it directly from the results.

GloVe is optional but gives better results, because it matches words by meaning (for example, "developer" and "engineer") rather than only by exact words. The GloVe file is too large to include in the installer, so download it once from https://drive.google.com/file/d/1-ZdLBiUosaZAZTZxglflJt8jghun1p1D/view?usp=sharing , keep it in a permanent location, and select it in Settings. After that, no internet connection is needed. Without GloVe, the app searches using TF-IDF only.

Your resumes and a `resumedb.json` file (which holds word counts and embeddings) are kept in the folder you chose. App settings are stored in your system's config folder.

To build and run from source, install Rust from https://rustup.rs and run:

```bash
git clone https://github.com/AryanKulkarni11042005/ResumeDB.git
cd ResumeDB
cargo run --release
```

On Linux, building requires: `sudo apt install libgtk-3-dev libxkbcommon-dev libgl1-mesa-dev`

To build an installer for your current system, run:

```bash
cargo install cargo-packager --locked
cargo packager --release
```

The installer will be in the `dist` folder. Installers for all three systems are built automatically by GitHub Actions when a version tag such as `v0.1.0` is pushed.

Created by Aryan Kulkarni.

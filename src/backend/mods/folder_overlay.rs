use super::content_files::ContentFiles;
use super::units;
use std::io;
use std::path::Path;

const README: &str = "Place custom files here to override Roblox content.\n\
A folder whose contents start with sounds/, textures/, fonts/, models/, shaders/ or materials/ \
is a mod, and its files land on the same paths inside the client.\n\
Any other folder keeps its own name in the path, so textures/Cursors/KeyboardMouse/ArrowCursor.png \
and sounds/ouch.ogg work as before.\n\
Name a file like ouch_Delete.ogg to remove the original sounds/ouch.ogg.\n";

pub fn create_folder(mods_directory: &Path) -> io::Result<()> {
    std::fs::create_dir_all(mods_directory)?;
    let readme = mods_directory.join("README.txt");
    if !readme.exists() {
        std::fs::write(readme, README)?;
    }
    Ok(())
}

pub fn apply(files: &mut ContentFiles, mods_directory: &Path, units: &[String]) -> io::Result<()> {
    for placement in units::placements(mods_directory, units)? {
        if placement.delete {
            files.remove(Path::new(&placement.target))?;
        } else {
            files.place_file(Path::new(&placement.target), &placement.source)?;
        }
    }
    Ok(())
}

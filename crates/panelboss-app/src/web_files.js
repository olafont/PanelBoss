// File access for the browser build.
//
// Where the browser has the File System Access API (Chrome, Edge), Open and
// Save use the real system file dialogs, and Save writes back to the file
// that was opened. Elsewhere, Open uses a plain file input and Save
// downloads the file.

// The project file currently open, when the browser gave us a handle to it.
let projectHandle = null;

// A new, blank document: Save must ask where to write again.
export function forgetProject() {
  projectHandle = null;
}

function isAbort(error) {
  return error && error.name === "AbortError";
}

function pickerTypes(description, mime, extension) {
  return [{ description, accept: { [mime]: ["." + extension] } }];
}

async function writeTo(handle, text) {
  const writable = await handle.createWritable();
  await writable.write(text);
  await writable.close();
}

function download(name, text, mime) {
  const url = URL.createObjectURL(new Blob([text], { type: mime }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// Ask where to save, then write. Returns the chosen file's handle, or null
// if the user cancelled. Throws if the browser has no save dialog or
// refuses to show one, so the caller can fall back to a download.
async function saveWithDialog(name, text, description, mime, extension) {
  const handle = await window.showSaveFilePicker({
    suggestedName: name,
    types: pickerTypes(description, mime, extension),
  });
  await writeTo(handle, text);
  return handle;
}

// Save the project. With `asNew` false, writes straight back to the open
// file if there is one. Resolves to the saved file's name, or null if the
// user cancelled.
export async function saveProject(name, text, asNew) {
  const mime = "application/json";
  if (!asNew && projectHandle) {
    try {
      await writeTo(projectHandle, text);
      return projectHandle.name;
    } catch (error) {
      if (isAbort(error)) return null;
      // Permission was refused or the file is gone: ask where to save.
    }
  }
  if (window.showSaveFilePicker) {
    try {
      projectHandle = await saveWithDialog(name, text, "PanelBoss Project", mime, "json");
      return projectHandle.name;
    } catch (error) {
      if (isAbort(error)) return null;
    }
  }
  download(name, text, mime);
  return name;
}

// Export a fabrication file. Resolves to true if it was written or
// downloaded, false if the user cancelled.
export async function exportFile(name, text, description, mime, extension) {
  if (window.showSaveFilePicker) {
    try {
      await saveWithDialog(name, text, description, mime, extension);
      return true;
    } catch (error) {
      if (isAbort(error)) return false;
    }
  }
  download(name, text, mime);
  return true;
}

function openWithInput() {
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".json,application/json";
    input.style.display = "none";
    input.addEventListener("change", async () => {
      const file = input.files && input.files[0];
      input.remove();
      resolve(file ? [file.name, await file.text()] : null);
    });
    input.addEventListener("cancel", () => {
      input.remove();
      resolve(null);
    });
    document.body.appendChild(input);
    input.click();
  });
}

// Let the user pick a project. Resolves to [file name, contents], or null
// if they cancelled.
export async function openProject() {
  if (window.showOpenFilePicker) {
    try {
      const [handle] = await window.showOpenFilePicker({
        types: pickerTypes("PanelBoss Project", "application/json", "json"),
      });
      const file = await handle.getFile();
      const text = await file.text();
      projectHandle = handle;
      return [file.name, text];
    } catch (error) {
      if (isAbort(error)) return null;
    }
  }
  const picked = await openWithInput();
  // A file from a plain input cannot be written back to.
  if (picked) projectHandle = null;
  return picked;
}

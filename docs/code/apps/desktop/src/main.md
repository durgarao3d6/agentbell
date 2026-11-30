# React entry
createRoot mounts Workspace; StrictMode checks development lifecycle behavior. CSS is imported locally. Recreate the mount and explain why missing root is fatal.

## Window presentation
The URL fragment selects Glance or Workspace. It is not an authorization boundary; Rust checks the invoking window label.

## Current implementation

isTauri detects the native host. getCurrentWindow obtains the native window label from Tauri metadata. Glance renders only for the glance window, and Workspace is the fallback for web development. Backend commands still enforce their own labels. Navigate the Glance window with a changed fragment to verify that view selection follows the window identity.

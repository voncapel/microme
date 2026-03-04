import { closeMainWindow, LaunchProps, showToast, Toast } from "@raycast/api";
import { execFile } from "child_process";

const MICROME_PATH = "/Applications/Microme.app/Contents/MacOS/Microme";

export default async function Command(props: LaunchProps<{ arguments: { query: string } }>) {
  const { query } = props.arguments;
  const url = `https://www.google.com/search?q=${encodeURIComponent(query)}`;

  await closeMainWindow();

  execFile(MICROME_PATH, [url], (error) => {
    if (error) {
      showToast({ style: Toast.Style.Failure, title: "Failed to launch Microme", message: error.message });
    }
  });
}

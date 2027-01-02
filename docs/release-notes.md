Settings, "always allow", and a notice when a newer version is out.

**[Setup guide](https://github.com/booomxd/nimblet/blob/main/docs/setup.md)**. You need 64-bit Windows 10 (1809) or 11, and Claude Code, signed in.

- **`setup.exe`** installs it for you, without administrator rights. Close Nimblet and run it over the old version; your chats, names and groups are kept
- **`portable.zip`** runs without installing
- **`SHA256SUMS.txt`** lets you check your download

New:

- **Settings**, at the bottom of the list of chats: the glass, text size, wider messages, Enter or Ctrl+Enter to send, the permission mode chats start in, when unused chats rest, and flashing on the taskbar
- **Always allow** on permission prompts, showing the exact rule it adds, and **Allow all edits** for one chat
- **Bypass permissions**, a mode that never asks. It is off until you turn it on in the settings and confirm, new chats never start in it, and it is shown in red. Claude can then run any command and delete any file, so [read this first](https://github.com/booomxd/nimblet/blob/main/docs/setup.md#bypass-permissions)
- a notice when a newer version is out. Nimblet asks GitHub when it starts, which you can turn off, and installs nothing by itself
- less memory with the glass turned off: about 42 MB instead of 61 MB for a new chat, on the PC it was measured on

Good to know:

- The files are not signed, so Windows may warn you before the first start.
- It has only been tried on one PC with an NVIDIA graphics card. [Reports](https://github.com/booomxd/nimblet/issues) from others are welcome.
- It uses messages of Claude Code that are not a documented interface, so a Claude Code update can break it.

Unofficial: not made or endorsed by Anthropic. "Claude" is Anthropic's trademark.

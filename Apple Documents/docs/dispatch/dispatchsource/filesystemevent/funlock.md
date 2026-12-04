---
title: "funlock"
path: /documentation/dispatch/dispatchsource/filesystemevent/funlock
url: https://developer.apple.com/documentation/dispatch/dispatchsource/filesystemevent/funlock
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# funlock

*Type Property*

The unlocking of the file system object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let funlock: DispatchSource.FileSystemEvent
```

## See Also

### File System Event Flags

- [`all`](all.md) — All changes related to the file system object.
- [`attrib`](attrib.md) — Changes to the metadata of the file system object.
- [`delete`](delete.md) — The deletion of the file system object.
- [`extend`](extend.md) — Changes to the size of the file system object.
- [`link`](link.md) — Changes to the link count of the file system object.
- [`rename`](rename.md) — Changes to the name of the file system object.
- [`revoke`](revoke.md) — The revocation of the file system object.
- [`write`](write.md) — The writing of data to the file system object.

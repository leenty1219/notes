---
title: "file"
path: /documentation/coretransferable/senttransferredfile/file
url: https://developer.apple.com/documentation/coretransferable/senttransferredfile/file
kind: property
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# file

*Instance Property*

A URL that describes the location of the file.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
let file: URL
```

## See Also

### Configuring a file transfer

- [`init(_:allowAccessingOriginalFile:)`](init(__allowaccessingoriginalfile_)~a7819b.md) — Creates a description of a file from the perspective of the sender.
- [`allowAccessingOriginalFile`](allowaccessingoriginalfile.md) — A Boolean value that indicates whether the receiver can read and write the original file. When set to `false`, the receiver can only gain access to a copy of the file.

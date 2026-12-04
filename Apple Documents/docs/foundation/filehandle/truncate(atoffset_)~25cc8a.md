---
title: "truncate(atOffset:)"
path: /documentation/foundation/filehandle/truncate(atoffset:)
url: https://developer.apple.com/documentation/foundation/filehandle/truncate(atoffset:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# truncate(atOffset:)

*Instance Method*

Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func truncate(atOffset offset: UInt64) throws
```

## Parameters

- `offset`: The offset within the file that marks the new end of the file.

## Discussion

If the file is extended (if `offset` is beyond the current end of file), the added characters are null bytes.

## See Also

### Operating on a file

- [`close()`](close().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing.
- [`synchronize()`](synchronize().md) — Causes all in-memory data and attributes of the file represented by the file handle to write to permanent storage.

---
title: "write(toFile:atomically:)"
path: /documentation/foundation/nsdata/write(tofile:atomically:)
url: https://developer.apple.com/documentation/foundation/nsdata/write(tofile:atomically:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# write(toFile:atomically:)

*Instance Method*

Writes the data object’s bytes to the file specified by a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func write(toFile path: String, atomically useAuxiliaryFile: Bool) -> Bool
```

## Parameters

- `path`: The location to which to write the receiver’s bytes. If `path` contains a tilde (~) character, you must expand it with [`expandingTildeInPath`](../nsstring/expandingtildeinpath.md) before invoking this method.
- `useAuxiliaryFile`: If [`true`](../../swift/true.md), the data is written to a backup file, and then—assuming no errors occur—the backup file is renamed to the name specified by `path`; otherwise, the data is written directly to `path`.

## Return Value

[`true`](../../swift/true.md) if the operation succeeds, otherwise [`false`](../../swift/false.md).

## Discussion

This method may not be appropriate when writing to publicly accessible files. To securely write data to a public location, use [`FileHandle`](../filehandle.md) instead. For more information, see [Securing File Operations](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html#//apple_ref/doc/uid/TP40002585-SW9) in [Secure Coding Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Introduction.html#//apple_ref/doc/uid/TP40002415).

## See Also

### Writing Data to a File

- [`write(toFile:options:)`](write(tofile_options_)~c29976.md) — Writes the data object’s bytes to the file specified by a given path.
- [`write(to:atomically:)`](write(to_atomically_)~8021e2.md) — Writes the data object’s bytes to the location specified by a given URL.
- [`write(to:options:)`](write(to_options_)~bb3d2b.md) — Writes the data object’s bytes to the location specified by a given URL.
- [`NSData.WritingOptions`](writingoptions.md) — Options for methods used to write data objects.

---
title: "appendingPathComponent(_:)"
path: /documentation/foundation/nsstring/appendingpathcomponent(_:)
url: https://developer.apple.com/documentation/foundation/nsstring/appendingpathcomponent(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# appendingPathComponent(_:)

*Instance Method*

Returns a new string made by appending to the receiver a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func appendingPathComponent(_ str: String) -> String
```

## Parameters

- `str`: The path component to append to the receiver.

## Return Value

A new string made by appending `aString` to the receiver, preceded if necessary by a path separator.

## Discussion

The following table illustrates the effect of this method on a variety of different paths, assuming that `aString` is supplied as “`scratch.tiff`”:

| Receiver’s String Value | Resulting String |
|---|---|
| “`/tmp`” | “`/tmp/scratch.tiff`” |
| “`/tmp/`” | “`/tmp/scratch.tiff`” |
| “`/`” | “`/scratch.tiff`” |
| “” (an empty string) | “`scratch.tiff`” |

Note that this method only works with file paths (not, for example, string representations of URLs).

## See Also

### Working with Paths

- [`path(withComponents:)`](path(withcomponents_)~d61045.md) — Returns a string built from the strings in a given array by concatenating them with a path separator between each pair.
- [`pathComponents`](pathcomponents.md) — The file-system path components of the receiver.
- [`completePath(into:caseSensitive:matchesInto:filterTypes:)`](completepath(into_casesensitive_matchesinto_filtertypes_)~21bf9c.md) — Interprets the receiver as a path in the file system and attempts to perform filename completion, returning a numeric value that indicates whether a match was possible, and by reference the longest path that matches the receiver.
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A file system-specific representation of the receiver.
- [`getFileSystemRepresentation(_:maxLength:)`](getfilesystemrepresentation(__maxlength_)~d7197a.md) — Interprets the receiver as a system-independent path and fills a buffer with a C-string in a format and encoding suitable for use with file-system calls.
- [`isAbsolutePath`](isabsolutepath.md) — A Boolean value that indicates whether the receiver represents an absolute path.
- [`lastPathComponent`](lastpathcomponent.md) — The last path component of the receiver.
- [`pathExtension`](pathextension.md) — The path extension, if any, of the string as interpreted as a path.
- [`abbreviatingWithTildeInPath`](abbreviatingwithtildeinpath.md) — A new string that replaces the current home directory portion of the current path with a tilde (`~`) character.
- [`appendingPathExtension(_:)`](appendingpathextension(__)~b0cea5.md) — Returns a new string made by appending to the receiver an extension separator followed by a given extension.
- [`deletingLastPathComponent`](deletinglastpathcomponent.md) — A new string made by deleting the last path component from the receiver, along with any final path separator.
- [`deletingPathExtension`](deletingpathextension.md) — A new string made by deleting the extension (if any, and only the last) from the receiver.
- [`expandingTildeInPath`](expandingtildeinpath.md) — A new string made by expanding the initial component of the receiver to its full path value.
- [`resolvingSymlinksInPath`](resolvingsymlinksinpath.md) — A new string made from the receiver by resolving all symbolic links and standardizing path.
- [`standardizingPath`](standardizingpath.md) — A new string made by removing extraneous path components from the receiver.

---
title: "completePath(into:caseSensitive:matchesInto:filterTypes:)"
path: /documentation/foundation/nsstring/completepath(into:casesensitive:matchesinto:filtertypes:)
url: https://developer.apple.com/documentation/foundation/nsstring/completepath(into:casesensitive:matchesinto:filtertypes:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# completePath(into:caseSensitive:matchesInto:filterTypes:)

*Instance Method*

Interprets the receiver as a path in the file system and attempts to perform filename completion, returning a numeric value that indicates whether a match was possible, and by reference the longest path that matches the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func completePath(into outputName: AutoreleasingUnsafeMutablePointer<NSString?>?, caseSensitive flag: Bool, matchesInto outputArray: AutoreleasingUnsafeMutablePointer<NSArray?>?, filterTypes: [String]?) -> Int
```

## Parameters

- `outputName`: Upon return, contains the longest path that matches the receiver.
- `flag`: If [`true`](../../swift/true.md), the method considers case for possible completions.
- `outputArray`: Upon return, contains all matching filenames.
- `filterTypes`: An array of `NSString` objects specifying path extensions to consider for completion. Only paths whose extensions (not including the extension separator) match one of these strings are included in `outputArray`. Pass `nil` if you don’t want to filter the output.

## Return Value

`0` if no matches are found and `1` if exactly one match is found. In the case of multiple matches, returns the actual number of matching paths if `outputArray` is provided, or simply a positive value if `outputArray` is `NULL`.

## Discussion

You can check for the existence of matches without retrieving by passing `NULL` as `outputArray`.

Note that this method only works with file paths (not, for example, string representations of URLs).

## See Also

### Working with Paths

- [`path(withComponents:)`](path(withcomponents_)~d61045.md) — Returns a string built from the strings in a given array by concatenating them with a path separator between each pair.
- [`pathComponents`](pathcomponents.md) — The file-system path components of the receiver.
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A file system-specific representation of the receiver.
- [`getFileSystemRepresentation(_:maxLength:)`](getfilesystemrepresentation(__maxlength_)~d7197a.md) — Interprets the receiver as a system-independent path and fills a buffer with a C-string in a format and encoding suitable for use with file-system calls.
- [`isAbsolutePath`](isabsolutepath.md) — A Boolean value that indicates whether the receiver represents an absolute path.
- [`lastPathComponent`](lastpathcomponent.md) — The last path component of the receiver.
- [`pathExtension`](pathextension.md) — The path extension, if any, of the string as interpreted as a path.
- [`abbreviatingWithTildeInPath`](abbreviatingwithtildeinpath.md) — A new string that replaces the current home directory portion of the current path with a tilde (`~`) character.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a new string made by appending to the receiver a given string.
- [`appendingPathExtension(_:)`](appendingpathextension(__)~b0cea5.md) — Returns a new string made by appending to the receiver an extension separator followed by a given extension.
- [`deletingLastPathComponent`](deletinglastpathcomponent.md) — A new string made by deleting the last path component from the receiver, along with any final path separator.
- [`deletingPathExtension`](deletingpathextension.md) — A new string made by deleting the extension (if any, and only the last) from the receiver.
- [`expandingTildeInPath`](expandingtildeinpath.md) — A new string made by expanding the initial component of the receiver to its full path value.
- [`resolvingSymlinksInPath`](resolvingsymlinksinpath.md) — A new string made from the receiver by resolving all symbolic links and standardizing path.
- [`standardizingPath`](standardizingpath.md) — A new string made by removing extraneous path components from the receiver.

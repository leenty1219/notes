---
title: "isSymbolicLink"
path: /documentation/foundation/filewrapper/issymboliclink
url: https://developer.apple.com/documentation/foundation/filewrapper/issymboliclink
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isSymbolicLink

*Instance Property*

A boolean that indicates whether the file wrapper object is a symbolic-link file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isSymbolicLink: Bool { get }
```

## Discussion

This property contains [`true`](../../swift/true.md) when the file wrapper object is a symbolic-link file wrapper, [`false`](../../swift/false.md) otherwise.

Invocations of [`read(from:options:)`](read(from_options_)~2dff49.md) may change the value contained by this property, if the type of the file on disk has changed.

## See Also

### Querying File Wrappers

- [`isRegularFile`](isregularfile.md) — This property contains a boolean value that indicates whether the file wrapper object is a regular-file.
- [`isDirectory`](isdirectory.md) — This property contains a boolean value indicating whether the file wrapper is a directory file wrapper.

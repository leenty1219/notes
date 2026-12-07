---
title: "isDirectory"
path: /documentation/foundation/filewrapper/isdirectory
url: https://developer.apple.com/documentation/foundation/filewrapper/isdirectory
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDirectory

*Instance Property*

This property contains a boolean value indicating whether the file wrapper is a directory file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isDirectory: Bool { get }
```

## Discussion

This property will contain YES when the file wrapper is a directory file wrapper, otherwise it contains NO.

> **Note**
>
>  Invocations of [`read(from:options:)`](read(from_options_)~2dff49.md) may change the value of this property, if the type of the file on disk has changed.

## See Also

### Querying File Wrappers

- [`isRegularFile`](isregularfile.md) — This property contains a boolean value that indicates whether the file wrapper object is a regular-file.
- [`isSymbolicLink`](issymboliclink.md) — A boolean that indicates whether the file wrapper object is a symbolic-link file wrapper.

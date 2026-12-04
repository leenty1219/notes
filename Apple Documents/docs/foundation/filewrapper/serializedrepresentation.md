---
title: "serializedRepresentation"
path: /documentation/foundation/filewrapper/serializedrepresentation
url: https://developer.apple.com/documentation/foundation/filewrapper/serializedrepresentation
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# serializedRepresentation

*Instance Property*

The contents of the file wrapper as an opaque data object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var serializedRepresentation: Data? { get }
```

## Discussion

This property contains a data object in the format used by the [`fileContents`](../../appkit/nspasteboard/pasteboardtype/filecontents.md) pasteboard type. This data object is also suitable for passing to [`init(serializedRepresentation:)`](init(serializedrepresentation_)~3dd086.md).

This property may be `nil` if the user modifies the contents of the file system node after you call [`read(from:options:)`](read(from_options_)~2dff49.md) or [`init(url:options:)`](init(url_options_)-70161~97c989.md), but before [`FileWrapper`](../filewrapper.md) has read the contents of the file.  You can use the [`immediate`](readingoptions/immediate.md) reading option to reduce the likelihood of this problem.

## See Also

### Related Documentation

- [`init(serializedRepresentation:)`](init(serializedrepresentation_)~3dd086.md) — Initializes the receiver as a regular-file file wrapper from given serialized data.

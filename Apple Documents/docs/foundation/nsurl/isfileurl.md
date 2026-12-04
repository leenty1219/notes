---
title: "isFileURL"
path: /documentation/foundation/nsurl/isfileurl
url: https://developer.apple.com/documentation/foundation/nsurl/isfileurl
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isFileURL

*Instance Property*

A boolean value that determines whether the receiver is a file URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isFileURL: Bool { get }
```

## Discussion

The property’s value is  [`true`](../../swift/true.md) if the receiver uses the file scheme, [`false`](../../swift/false.md) otherwise. Both file path and file reference URLs are considered to be file URLs.

If this property’s value is [`true`](../../swift/true.md), then the receiver’s [`path`](path.md) property contains a suitable value for input into [`FileManager`](../filemanager.md) or `NSPathUtilities`.

## See Also

### Querying an NSURL

- [`checkResourceIsReachableAndReturnError(_:)`](checkresourceisreachableandreturnerror(__)~7c31cd.md) — Returns whether the resource pointed to by a file URL can be reached.
- [`isFileReferenceURL()`](isfilereferenceurl().md) — Returns whether the URL is a file reference URL.

---
title: "isFileReferenceURL()"
path: /documentation/foundation/nsurl/isfilereferenceurl()
url: https://developer.apple.com/documentation/foundation/nsurl/isfilereferenceurl()
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isFileReferenceURL()

*Instance Method*

Returns whether the URL is a file reference URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isFileReferenceURL() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the URL is a file reference URL; otherwise, [`false`](../../swift/false.md).

## See Also

### Querying an NSURL

- [`checkResourceIsReachableAndReturnError(_:)`](checkresourceisreachableandreturnerror(__)~7c31cd.md) — Returns whether the resource pointed to by a file URL can be reached.
- [`isFileURL`](isfileurl.md) — A boolean value that determines whether the receiver is a file URL.

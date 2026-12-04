---
title: "archiverWillFinish(_:)"
path: /documentation/foundation/nskeyedarchiverdelegate/archiverwillfinish(_:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiverdelegate/archiverwillfinish(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# archiverWillFinish(_:)

*Instance Method*

Notifies the delegate that encoding is about to finish.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func archiverWillFinish(_ archiver: NSKeyedArchiver)
```

## Parameters

- `archiver`: The archiver that sent the message.

## See Also

### Encoding Data and Objects

- [`archiver(_:didEncode:)`](archiver(__didencode_)~8f989b.md) — Informs the delegate that a given object has been encoded.
- [`archiverDidFinish(_:)`](archiverdidfinish(__)~a7d507.md) — Notifies the delegate that encoding has finished.
- [`archiver(_:willEncode:)`](archiver(__willencode_)~8815b9.md) — Informs the delegate that `object` is about to be encoded.
- [`archiver(_:willReplace:with:)`](archiver(__willreplace_with_)~abbb43.md) — Informs the delegate that one given object is being substituted for another given object.

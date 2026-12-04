---
title: "errorCode"
path: /documentation/foundation/netservice/errorcode-swift.type.property
url: https://developer.apple.com/documentation/foundation/netservice/errorcode-swift.type.property
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+"
---

# errorCode

*Type Property*

This key identifies the error that occurred during the most recent operation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+

```swift
class let errorCode: String
```

## See Also

### Constants

- [`errorDomain`](errordomain.md) — This key identifies the originator of the error, which is either the `NSNetService` object or the mach network layer. For most errors, you should not need the value provided by this key.

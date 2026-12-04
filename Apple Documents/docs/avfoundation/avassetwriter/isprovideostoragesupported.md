---
title: "isProVideoStorageSupported"
path: /documentation/avfoundation/avassetwriter/isprovideostoragesupported
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/isprovideostoragesupported
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# isProVideoStorageSupported

*Instance Property*

Indicates whether the receiver supports writing to pre-allocated storage on this device for high data rate video capture formats such as ProRes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var isProVideoStorageSupported: Bool { get }
```

## Discussion

Check this value prior to setting the `usesProVideoStorage` property to avoid exceptions when pre-allocated storage is not supported.

---
title: "init(shareURLs:)"
path: /documentation/cloudkit/cksharerequestaccessoperation/init(shareurls:)
url: https://developer.apple.com/documentation/cloudkit/cksharerequestaccessoperation/init(shareurls:)
kind: init
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(shareURLs:)

*Initializer*

Creates a share request access operation configured with specified share URLs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init(shareURLs: [URL])
```

## Parameters

- `shareURLs`: An array of `NSURL` objects representing the shares to request access to.

## Return Value

A configured [`CKShareRequestAccessOperation`](../cksharerequestaccessoperation.md) instance.

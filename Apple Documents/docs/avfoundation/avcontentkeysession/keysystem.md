---
title: "keySystem"
path: /documentation/avfoundation/avcontentkeysession/keysystem
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/keysystem
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# keySystem

*Instance Property*

The type of key system used to retrieve keys.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
var keySystem: AVContentKeySystem { get }
```

## Discussion

Valid values for keySystem are [`fairPlayStreaming`](../avcontentkeysystem/fairplaystreaming.md) and [`clearKey`](../avcontentkeysystem/clearkey.md).

## See Also

### Inspecting the session

- [`AVContentKeySystem`](../avcontentkeysystem.md) — A key-delivery method for a content key session.
- [`storageURL`](storageurl.md) — A URL that points to a writable storage directory.

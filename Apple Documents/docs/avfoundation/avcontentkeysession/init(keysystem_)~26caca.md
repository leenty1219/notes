---
title: "init(keySystem:)"
path: /documentation/avfoundation/avcontentkeysession/init(keysystem:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/init(keysystem:)
kind: init
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(keySystem:)

*Initializer*

Creates a content key session to manage a collection of content decryption keys.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 7.0+

```swift
convenience init(keySystem: AVContentKeySystem)
```

## Parameters

- `keySystem`: A valid key system used to retrieve keys.

## Return Value

Returns a new [`AVContentKeySession`](../avcontentkeysession.md) instance.

## Discussion

The `AVContentKeySession` instance returned is capable of managing a collection of content decryption keys that correspond to the input key system. An [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) is raised when the value of `keySystem` is unsupported.

## See Also

### Creating a session

- [`init(keySystem:storageDirectoryAt:)`](init(keysystem_storagedirectoryat_)~275de3.md) — Creates a content key session to manage a collection of content decryption keys; points to a directory that stores abnormal session termination reports.

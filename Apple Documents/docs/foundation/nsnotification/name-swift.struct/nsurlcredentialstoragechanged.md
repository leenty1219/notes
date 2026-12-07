---
title: "NSURLCredentialStorageChanged"
path: /documentation/foundation/nsnotification/name-swift.struct/nsurlcredentialstoragechanged
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsurlcredentialstoragechanged
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# NSURLCredentialStorageChanged

*Type Property*

A notification posted when the set of stored credentials changes.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
static let NSURLCredentialStorageChanged: NSNotification.Name
```

## Discussion

The notification’s [`object`](../../notification/object.md) is the [`URLCredentialStorage`](../../urlcredentialstorage.md) instance that changed. This notification does not contain a [`userInfo`](../../notification/userinfo.md) dictionary.

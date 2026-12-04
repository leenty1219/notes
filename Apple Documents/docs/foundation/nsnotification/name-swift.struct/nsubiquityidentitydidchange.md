---
title: "NSUbiquityIdentityDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/nsubiquityidentitydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsubiquityidentitydidchange
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUbiquityIdentityDidChange

*Type Property*

Sent after the iCloud (“ubiquity”) identity has changed.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let NSUbiquityIdentityDidChange: NSNotification.Name
```

## Discussion

The system generates this notification when the user logs into or out of an iCloud account or enables or disables the syncing of documents and data. This notification is your cue to update caches and any interface elements displaying iCloud–related content. For example, hide all references to iCloud files when the user logs out of iCloud.

When your app receives this notification, get the new token from the [`ubiquityIdentityToken`](../../filemanager/ubiquityidentitytoken.md) instance property. The value of that token is `nil` if the user disabled iCloud or logged out. There is no `userInfo` dictionary.

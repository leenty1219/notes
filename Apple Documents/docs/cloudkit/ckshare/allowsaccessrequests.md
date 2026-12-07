---
title: "allowsAccessRequests"
path: /documentation/cloudkit/ckshare/allowsaccessrequests
url: https://developer.apple.com/documentation/cloudkit/ckshare/allowsaccessrequests
kind: property
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# allowsAccessRequests

*Instance Property*

Indicates whether uninvited users can request access to this share.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var allowsAccessRequests: Bool { get set }
```

## Discussion

By default, this property is `NO`. When this property is `YES`, uninvited users can request access to the share if they discover the share URL. When this property is `NO`, the server prevents uninvited users from requesting access and does not indicate whether the share exists.

Only the share owner or an administrator can modify this property. If another participant attempts to modify this property, CloudKit throws an exception.

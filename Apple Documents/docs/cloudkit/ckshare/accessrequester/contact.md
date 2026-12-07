---
title: "contact"
path: /documentation/cloudkit/ckshare/accessrequester/contact
url: https://developer.apple.com/documentation/cloudkit/ckshare/accessrequester/contact
kind: property
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# contact

*Instance Property*

A displayable CNContact representing the requester.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@NSCopying var contact: CNContact { get }
```

## Discussion

If the requester doesn’t exist in the user’s contacts or is not accessible, returns a newly created `CNContact`. This provides formatted requester information suitable for display in the application’s UI.

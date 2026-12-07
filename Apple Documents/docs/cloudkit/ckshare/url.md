---
title: "url"
path: /documentation/cloudkit/ckshare/url
url: https://developer.apple.com/documentation/cloudkit/ckshare/url
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# url

*Instance Property*

The Uniform Resource Locator (URL) for inviting participants to the share.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var url: URL? { get }
```

## Discussion

This property is only available after saving a share record to the server. This URL is stable and persists across shares and reshares of the same root record.

## See Also

### Accessing the Share’s Attributes

- [`owner`](owner.md) — The participant that represents the share’s owner.
- [`currentUserParticipant`](currentuserparticipant.md) — The participant that represents the current user.
- [`participants`](participants.md) — An array that contains the share’s participants.

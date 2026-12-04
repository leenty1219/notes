---
title: "currentUserParticipant"
path: /documentation/cloudkit/ckshare/currentuserparticipant
url: https://developer.apple.com/documentation/cloudkit/ckshare/currentuserparticipant
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# currentUserParticipant

*Instance Property*

The participant that represents the current user.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var currentUserParticipant: CKShare.Participant? { get }
```

## See Also

### Accessing the Share’s Attributes

- [`owner`](owner.md) — The participant that represents the share’s owner.
- [`participants`](participants.md) — An array that contains the share’s participants.
- [`url`](url.md) — The Uniform Resource Locator (URL) for inviting participants to the share.

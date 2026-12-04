---
title: "owner"
path: /documentation/cloudkit/ckshare/owner
url: https://developer.apple.com/documentation/cloudkit/ckshare/owner
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# owner

*Instance Property*

The participant that represents the share’s owner.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var owner: CKShare.Participant { get }
```

## See Also

### Accessing the Share’s Attributes

- [`currentUserParticipant`](currentuserparticipant.md) — The participant that represents the current user.
- [`participants`](participants.md) — An array that contains the share’s participants.
- [`url`](url.md) — The Uniform Resource Locator (URL) for inviting participants to the share.

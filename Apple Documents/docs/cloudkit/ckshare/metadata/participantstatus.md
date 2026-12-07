---
title: "participantStatus"
path: /documentation/cloudkit/ckshare/metadata/participantstatus
url: https://developer.apple.com/documentation/cloudkit/ckshare/metadata/participantstatus
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# participantStatus

*Instance Property*

The share’s participation status for the user who retrieves the metadata.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var participantStatus: CKShare.ParticipantAcceptanceStatus { get }
```

## See Also

### Accessing the Participant’s Capabilities

- [`participantRole`](participantrole.md) — The share’s participant role for the user who retrieves the metadata.
- [`participantPermission`](participantpermission.md) — The share’s permissions for the user who retrieves the metadata.

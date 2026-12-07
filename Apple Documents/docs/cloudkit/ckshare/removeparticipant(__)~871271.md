---
title: "removeParticipant(_:)"
path: /documentation/cloudkit/ckshare/removeparticipant(_:)
url: https://developer.apple.com/documentation/cloudkit/ckshare/removeparticipant(_:)
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# removeParticipant(_:)

*Instance Method*

Removes a participant from the share.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func removeParticipant(_ participant: CKShare.Participant)
```

## Parameters

- `participant`: The participant to remove from the share.

## Discussion

To modify the list of participants, a share’s [`publicPermission`](publicpermission.md) must be [`CKShare.ParticipantPermission.none`](participantpermission/none.md). You can’t mix and match public and private users in the same share. You can only add certain participant types with this API. See [`CKShare.Participant`](participant.md) for more information.

## See Also

### Configuring the Share

- [`publicPermission`](publicpermission.md) — The permission for anyone with access to the share’s URL.
- [`addParticipant(_:)`](addparticipant(__)~3d0ecc.md) — Adds a participant to the share.
- [`CKShare.Participant`](participant.md) — An object that describes a user’s participation in a share.

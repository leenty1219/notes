---
title: "publicPermission"
path: /documentation/cloudkit/ckshare/publicpermission
url: https://developer.apple.com/documentation/cloudkit/ckshare/publicpermission
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# publicPermission

*Instance Property*

The permission for anyone with access to the share’s URL.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var publicPermission: CKShare.ParticipantPermission { get set }
```

## Discussion

Setting this property’s value to be more permissive than [`CKShare.ParticipantPermission.none`](participantpermission/none.md) allows any user with the share’s URL to join. CloudKit removes all public participants when you save the share if you set the property’s value to [`CKShare.ParticipantPermission.none`](participantpermission/none.md).

The default value is [`CKShare.ParticipantPermission.none`](participantpermission/none.md)

## See Also

### Configuring the Share

- [`addParticipant(_:)`](addparticipant(__)~3d0ecc.md) — Adds a participant to the share.
- [`removeParticipant(_:)`](removeparticipant(__)~871271.md) — Removes a participant from the share.
- [`CKShare.Participant`](participant.md) — An object that describes a user’s participation in a share.

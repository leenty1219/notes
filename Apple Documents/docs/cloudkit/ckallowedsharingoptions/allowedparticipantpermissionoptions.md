---
title: "allowedParticipantPermissionOptions"
path: /documentation/cloudkit/ckallowedsharingoptions/allowedparticipantpermissionoptions
url: https://developer.apple.com/documentation/cloudkit/ckallowedsharingoptions/allowedparticipantpermissionoptions
kind: property
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# allowedParticipantPermissionOptions

*Instance Property*

The permission option the system uses to control whether a user can grant read-only or write access.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var allowedParticipantPermissionOptions: CKSharingParticipantPermissionOption { get set }
```

## See Also

### Configuring the options

- [`allowedParticipantAccessOptions`](allowedparticipantaccessoptions.md) — The permission option the system uses to control whether a user can share publicly or privately.
- [`CKSharingParticipantAccessOption`](../cksharingparticipantaccessoption.md) — An object that controls participant access options.
- [`CKSharingParticipantPermissionOption`](../cksharingparticipantpermissionoption.md) — An object that controls participant permission options.

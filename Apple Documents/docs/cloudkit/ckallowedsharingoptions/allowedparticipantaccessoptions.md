---
title: "allowedParticipantAccessOptions"
path: /documentation/cloudkit/ckallowedsharingoptions/allowedparticipantaccessoptions
url: https://developer.apple.com/documentation/cloudkit/ckallowedsharingoptions/allowedparticipantaccessoptions
kind: property
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# allowedParticipantAccessOptions

*Instance Property*

The permission option the system uses to control whether a user can share publicly or privately.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var allowedParticipantAccessOptions: CKSharingParticipantAccessOption { get set }
```

## See Also

### Configuring the options

- [`allowedParticipantPermissionOptions`](allowedparticipantpermissionoptions.md) — The permission option the system uses to control whether a user can grant read-only or write access.
- [`CKSharingParticipantAccessOption`](../cksharingparticipantaccessoption.md) — An object that controls participant access options.
- [`CKSharingParticipantPermissionOption`](../cksharingparticipantpermissionoption.md) — An object that controls participant permission options.

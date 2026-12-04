---
title: "standard"
path: /documentation/cloudkit/ckallowedsharingoptions/standard
url: https://developer.apple.com/documentation/cloudkit/ckallowedsharingoptions/standard
kind: property
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# standard

*Type Property*

An object set to the most permissive sharing options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class var standard: CKAllowedSharingOptions { get }
```

## Discussion

The `standardOptions` has [`allowedParticipantPermissionOptions`](allowedparticipantpermissionoptions.md) set to [`any`](../cksharingparticipantpermissionoption/any.md) and [`allowedParticipantAccessOptions`](allowedparticipantaccessoptions.md) set to [`any`](../cksharingparticipantaccessoption/any.md).

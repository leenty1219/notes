---
title: "acceptanceStatus"
path: /documentation/cloudkit/ckshare/participant/acceptancestatus-swift.property
url: https://developer.apple.com/documentation/cloudkit/ckshare/participant/acceptancestatus-swift.property
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# acceptanceStatus

*Instance Property*

The current state of the user’s acceptance of the share.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var acceptanceStatus: CKShare.ParticipantAcceptanceStatus { get }
```

## Discussion

This property contains the current state of the participant’s acceptance of the share. For a list of possible values, see [`CKShare.ParticipantAcceptanceStatus`](../participantacceptancestatus.md).

## See Also

### Accessing the Participant’s Status

- [`CKShare.Participant.AcceptanceStatus`](acceptancestatus-swift.typealias.md) — A type that represents the acceptance status of the participant.
- [`CKShare.ParticipantAcceptanceStatus`](../participantacceptancestatus.md) — Constants that represent the status of a participant.

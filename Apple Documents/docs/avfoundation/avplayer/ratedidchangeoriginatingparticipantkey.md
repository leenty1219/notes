---
title: "rateDidChangeOriginatingParticipantKey"
path: /documentation/avfoundation/avplayer/ratedidchangeoriginatingparticipantkey
url: https://developer.apple.com/documentation/avfoundation/avplayer/ratedidchangeoriginatingparticipantkey
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# rateDidChangeOriginatingParticipantKey

*Type Property*

A key to retrieve the identifier of the participant that originates the rate change.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class let rateDidChangeOriginatingParticipantKey: String
```

## Discussion

The associated value is a UUID of a participant in the playback coordinator’s [`otherParticipants`](../avplaybackcoordinator/otherparticipants.md) array.

## See Also

### User information keys

- [`rateDidChangeReasonKey`](ratedidchangereasonkey.md) — A key to retrieve the reason for the rate change.
- [`AVPlayer.RateDidChangeReason`](ratedidchangereason.md) — A structure that represents a rate change reason.

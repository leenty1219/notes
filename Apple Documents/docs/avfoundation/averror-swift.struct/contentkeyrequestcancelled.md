---
title: "contentKeyRequestCancelled"
path: /documentation/avfoundation/averror-swift.struct/contentkeyrequestcancelled
url: https://developer.apple.com/documentation/avfoundation/averror-swift.struct/contentkeyrequestcancelled
kind: property
module: AVFoundation
platforms: "iOS 14.6+, iPadOS 14.6+, Mac Catalyst 14.6+, macOS 11.4+, tvOS 14.6+, visionOS 1.0+, watchOS 7.5+"
---

# contentKeyRequestCancelled

*Type Property*

The app canceled a request to retrieve a content key.

**Availability:** iOS 14.6+, iPadOS 14.6+, Mac Catalyst 14.6+, macOS 11.4+, tvOS 14.6+, visionOS 1.0+, watchOS 7.5+

```swift
static var contentKeyRequestCancelled: AVError.Code { get }
```

## See Also

### Error codes

- [`AVError.Code`](code.md) — An enumeration that defines the errors that framework operations can generate.
- [`airPlayControllerRequiresInternet`](airplaycontrollerrequiresinternet.md) — The AirPlay controller requires an internet connection to function.
- [`airPlayReceiverRequiresInternet`](airplayreceiverrequiresinternet.md) — The AirPlay receiver requires an internet connection to function.
- [`airPlayReceiverTemporarilyUnavailable`](airplayreceivertemporarilyunavailable.md) — An AirPlay receiver is temporarily unavailable.
- [`applicationIsNotAuthorizedToUseDevice`](applicationisnotauthorizedtousedevice.md) — The user denied this app permission to capture media.
- [`applicationIsNotAuthorized`](applicationisnotauthorized.md) — The app isn’t authorized to play media.
- [`autoWhiteBalanceNotLocked`](autowhitebalancenotlocked.md)
- [`compositionTrackSegmentsNotContiguous`](compositiontracksegmentsnotcontiguous.md) — The composition can’t add the source media because it contains gaps.
- [`contentIsNotAuthorized`](contentisnotauthorized.md) — The user isn’t authorized to play the media.
- [`contentIsProtected`](contentisprotected.md) — The app isn’t authorized to open the media.
- [`contentIsUnavailable`](contentisunavailable.md) — The captured content is unavailable.
- [`contentNotUpdated`](contentnotupdated.md) — The system couldn’t update the captured content.
- [`createContentKeyRequestFailed`](createcontentkeyrequestfailed.md) — The app couldn’t create a content key request.
- [`decodeFailed`](decodefailed.md) — The system failed to decode the media.
- [`decoderNotFound`](decodernotfound.md) — The system can’t find a suitable decoder for the media.

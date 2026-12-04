---
title: "airPlayControllerRequiresInternet"
path: /documentation/avfoundation/averror-swift.struct/airplaycontrollerrequiresinternet
url: https://developer.apple.com/documentation/avfoundation/averror-swift.struct/airplaycontrollerrequiresinternet
kind: property
module: AVFoundation
platforms: "iOS 8.3+, iPadOS 8.3+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.3+"
---

# airPlayControllerRequiresInternet

*Type Property*

The AirPlay controller requires an internet connection to function.

**Availability:** iOS 8.3+, iPadOS 8.3+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.3+

```swift
static var airPlayControllerRequiresInternet: AVError.Code { get }
```

## See Also

### Error codes

- [`AVError.Code`](code.md) — An enumeration that defines the errors that framework operations can generate.
- [`airPlayReceiverRequiresInternet`](airplayreceiverrequiresinternet.md) — The AirPlay receiver requires an internet connection to function.
- [`airPlayReceiverTemporarilyUnavailable`](airplayreceivertemporarilyunavailable.md) — An AirPlay receiver is temporarily unavailable.
- [`applicationIsNotAuthorizedToUseDevice`](applicationisnotauthorizedtousedevice.md) — The user denied this app permission to capture media.
- [`applicationIsNotAuthorized`](applicationisnotauthorized.md) — The app isn’t authorized to play media.
- [`autoWhiteBalanceNotLocked`](autowhitebalancenotlocked.md)
- [`compositionTrackSegmentsNotContiguous`](compositiontracksegmentsnotcontiguous.md) — The composition can’t add the source media because it contains gaps.
- [`contentIsNotAuthorized`](contentisnotauthorized.md) — The user isn’t authorized to play the media.
- [`contentIsProtected`](contentisprotected.md) — The app isn’t authorized to open the media.
- [`contentIsUnavailable`](contentisunavailable.md) — The captured content is unavailable.
- [`contentKeyRequestCancelled`](contentkeyrequestcancelled.md) — The app canceled a request to retrieve a content key.
- [`contentNotUpdated`](contentnotupdated.md) — The system couldn’t update the captured content.
- [`createContentKeyRequestFailed`](createcontentkeyrequestfailed.md) — The app couldn’t create a content key request.
- [`decodeFailed`](decodefailed.md) — The system failed to decode the media.
- [`decoderNotFound`](decodernotfound.md) — The system can’t find a suitable decoder for the media.

---
title: "incorrectlyConfigured"
path: /documentation/avfoundation/averror-swift.struct/incorrectlyconfigured
url: https://developer.apple.com/documentation/avfoundation/averror-swift.struct/incorrectlyconfigured
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# incorrectlyConfigured

*Type Property*

The system is incorrectly configured for the requested operation.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
static var incorrectlyConfigured: AVError.Code { get }
```

## Discussion

The system raises this error when you attempt to perform an incorrectly configured operation. For example, HTTP Live Streaming presents only a single video and audio track at a time. If you’re using [`AVAssetWriter`](../avassetwriter.md) to generate a fragmented MPEG-4 asset for streaming, adding more that one video and audio [`AVAssetWriterInput`](../avassetwriterinput.md) to the asset writer generates an error when you start writing.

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
- [`contentKeyRequestCancelled`](contentkeyrequestcancelled.md) — The app canceled a request to retrieve a content key.
- [`contentNotUpdated`](contentnotupdated.md) — The system couldn’t update the captured content.
- [`createContentKeyRequestFailed`](createcontentkeyrequestfailed.md) — The app couldn’t create a content key request.
- [`decodeFailed`](decodefailed.md) — The system failed to decode the media.

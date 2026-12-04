---
title: "AVCaptureSession.InterruptionReason"
path: /documentation/avfoundation/avcapturesession/interruptionreason
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/interruptionreason
kind: enum
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureSession.InterruptionReason

*Enumeration*

Constants identifying the reason a capture session was interrupted, found in an [`wasInterruptedNotification`](wasinterruptednotification.md) user info dictionary.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
enum InterruptionReason
```

## Topics

### Constants

- [`AVCaptureSession.InterruptionReason.videoDeviceNotAvailableInBackground`](interruptionreason/videodevicenotavailableinbackground.md) — An interruption caused by the app being sent to the background while using a camera.
- [`AVCaptureSession.InterruptionReason.audioDeviceInUseByAnotherClient`](interruptionreason/audiodeviceinusebyanotherclient.md) — An interruption caused by the audio hardware temporarily being made unavailable (for example, for a phone call or alarm).
- [`AVCaptureSession.InterruptionReason.videoDeviceInUseByAnotherClient`](interruptionreason/videodeviceinusebyanotherclient.md) — An interruption caused by the video device temporarily being made unavailable (for example, when used by another capture session).
- [`AVCaptureSession.InterruptionReason.videoDeviceNotAvailableWithMultipleForegroundApps`](interruptionreason/videodevicenotavailablewithmultipleforegroundapps.md) — An interruption caused when your app is running in Slide Over, Split View, or Picture in Picture mode on iPad.
- [`AVCaptureSession.InterruptionReason.videoDeviceNotAvailableDueToSystemPressure`](interruptionreason/videodevicenotavailableduetosystempressure.md) — An interruption due to system pressure, such as thermal duress.
- [`AVCaptureSession.InterruptionReason.sensitiveContentMitigationActivated`](interruptionreason/sensitivecontentmitigationactivated.md) — An interruption caused by a `SCVideoStreamAnalyzer` when it detects sensitive content on an associated [`AVCaptureDeviceInput`](../avcapturedeviceinput.md).  To resume your capture session, call your analyzer’s `SCVideoStreamAnalyzer/con...

### Initializers

- [`init(rawValue:)`](interruptionreason/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User-infomation keys

- [`AVCaptureSessionInterruptionSystemPressureStateKey`](../avcapturesessioninterruptionsystempressurestatekey.md) — A key to retrieve a state value that indicates the system pressure level and contributing factors that caused the interruption.
- [`AVCaptureSessionInterruptionReasonKey`](../avcapturesessioninterruptionreasonkey.md) — Key to retrieve information about a capture interruption from a [`wasInterruptedNotification`](wasinterruptednotification.md) user info dictionary.

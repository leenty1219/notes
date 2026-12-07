---
title: "requestAccess(for:completionHandler:)"
path: /documentation/avfoundation/avcapturedevice/requestaccess(for:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/requestaccess(for:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 17.0+, visionOS 1.0+"
---

# requestAccess(for:completionHandler:)

*Type Method*

Requests the user’s permission to allow the app to capture media of a particular type.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 17.0+, visionOS 1.0+

```swift
class func requestAccess(for mediaType: AVMediaType, completionHandler handler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
class func requestAccess(for mediaType: AVMediaType) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `mediaType`: A media type for which to check the authorization status. The supported media types are [`video`](../avmediatype/video.md) and [`audio`](../avmediatype/audio.md).
- `handler`: A callback the system invokes with a Boolean value that indicates whether the user granted or denied access to your app.

  Return control to the main queue or [`MainActor`](../../swift/mainactor.md) before performing user interface updates.

## Mentioned in

- [Requesting authorization to capture and save media](../requesting-authorization-to-capture-and-save-media.md)

## Discussion

Capturing media requires explicit permission from the user. An app’s default authorization status is [`AVAuthorizationStatus.notDetermined`](../avauthorizationstatus/notdetermined.md), which means the user hasn’t yet granted it permission to capture media. The first time you create an [`AVCaptureDeviceInput`](../avcapturedeviceinput.md) object for a media type that requires permission, the system automatically displays an alert to request recording permission. Alternatively, call this method to prompt the user at a time of your choosing. The system saves the user’s selection so that it doesn’t have to prompt the user again. A user can change their authorization status in the Settings app.

> **Important**
>
>  Your app must provide an explanation for its use of capture devices using the [`NSCameraUsageDescription`](../../bundleresources/information-property-list/nscamerausagedescription.md) and [`NSMicrophoneUsageDescription`](../../bundleresources/information-property-list/nsmicrophoneusagedescription.md) Info.plist keys. The system presents the strings you set for these keys when prompting the user for permission, and thereafter in the Settings app. Calling this method or attempting to start a capture session without a usage description raises an exception.

Calling this method doesn’t block the thread while the system is prompting the user for access. However, until the grants permission, the system only vends black video frames and silent audio samples.

> **Note**
>
>  Calling this method with a media type of [`audio`](../avmediatype/audio.md) is equivalent to calling the [`requestRecordPermission(_:)`](../../avfaudio/avaudiosession/requestrecordpermission(__)~94d0ae.md) method on [`AVAudioSession`](../../avfaudio/avaudiosession.md).

## See Also

### Authorizing device access

- [`authorizationStatus(for:)`](authorizationstatus(for_)~3243b9.md) — Returns an authorization status that indicates whether the user grants the app permission to capture media of a particular type.
- [`AVAuthorizationStatus`](../avauthorizationstatus.md) — Constants that indicate the status of an app’s authorization to capture media.

---
title: "present(completionHandler:)"
path: /documentation/avfoundation/avcapturedeskviewapplication/present(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedeskviewapplication/present(completionhandler:)
kind: method
module: AVFoundation
platforms: "Mac Catalyst 16.1+, macOS 13.0+"
---

# present(completionHandler:)

*Instance Method*

Launches Desk View with no additional configuration and then performs a completion handler if you specify it.

**Availability:** Mac Catalyst 16.1+, macOS 13.0+

```swift
func present(completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: Mac Catalyst, macOS*

```swift
func present() async throws
```
*Platforms: Mac Catalyst, macOS*

## Parameters

- `completionHandler`: The code to perform after the system displays Desk View.

## Discussion

If the Desk View app is already running, this method brings it to the front. If Desk View is in the Dock, this method opens it and brings it to the front.

Desk View launches in setup mode. This mode shows the full field of view of an ultrawide camera with a superimposed trapezoid that indicates the cropped desk region to display. The system displays this region after the user completes setup and starts Desk View.

## See Also

### Presenting the Desk View app

- [`present(launchConfiguration:completionHandler:)`](present(launchconfiguration_completionhandler_)~b6c7b1.md) — Launches Desk View with the configuration and completion handler that you specify.
- [`AVCaptureDeskViewApplication.LaunchConfiguration`](launchconfiguration.md) — An object that configures how to present Desk View.

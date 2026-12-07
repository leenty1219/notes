---
title: "registerForLaunch(onQuickSwitchStateEvents:)"
path: /documentation/coretelephony/ctquickswitchmanager/registerforlaunch(onquickswitchstateevents:)
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager/registerforlaunch(onquickswitchstateevents:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# registerForLaunch(onQuickSwitchStateEvents:)

*Type Method*

Registers the calling app for background launch whenever the device’s quick switch state changes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class func registerForLaunch(onQuickSwitchStateEvents completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
class func registerForLaunchOnQuickSwitchStateEvents() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `completionHandler`: A completion handler the framework calls after processing the request. The parameter passed to the completion handler indicates whether the request succeeded, failed, or ended in an unknown state.

## Discussion

> **Important**
>
> This only applies to apps that someone has set to be the default messaging or default calling app. For more information on becoming the default messaging app, see [Preparing your app to be the default messaging app](../../messages/preparing-your-app-to-be-the-default-messaging-app.md). For more info on becoming the default calling app, see [Preparing your app to be the default calling app](../../callkit/preparing-your-app-to-be-the-default-calling-app.md).

Call this method when you want to register the current device to receive quick switch event notifications when your app isn’t running.

If an app successfully registers to receive these events, the system allocates runtime to the app to process state changes even if it’s not currently running at the time of a stage change.

Registration persists until the app explicitly removes itself with [`unregisterForLaunch(onQuickSwitchStateEvents:)`](unregisterforlaunch(onquickswitchstateevents_)~9d3949.md).

The framework calls the completion handler with a non-`nil` error if the app is not eligible to register.

## See Also

### Registering and unregistering for quick switch events

- [`unregisterForLaunch(onQuickSwitchStateEvents:)`](unregisterforlaunch(onquickswitchstateevents_)~9d3949.md) — Removes the calling app’s registration for background launch on quick switch state changes.

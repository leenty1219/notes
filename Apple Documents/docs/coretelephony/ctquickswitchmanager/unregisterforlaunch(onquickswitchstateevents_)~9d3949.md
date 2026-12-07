---
title: "unregisterForLaunch(onQuickSwitchStateEvents:)"
path: /documentation/coretelephony/ctquickswitchmanager/unregisterforlaunch(onquickswitchstateevents:)
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager/unregisterforlaunch(onquickswitchstateevents:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# unregisterForLaunch(onQuickSwitchStateEvents:)

*Type Method*

Removes the calling app’s registration for background launch on quick switch state changes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class func unregisterForLaunch(onQuickSwitchStateEvents completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
class func unregisterForLaunchOnQuickSwitchStateEvents() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `completionHandler`: A completion handler the framework calls after processing the request. The parameter passed to the completion handler indicates whether the request succeeded, failed, or ended in an unknown state.

## Discussion

Call this method when you want to de-register the current device so it no longer receives quick switch event notifications when your app isn’t running.

After this call succeeds, the system no longer launches the app  in the background when the device’s QuickSwitch state transitions. The framework calls the completion handler with a non-`nil` error if the app was not previously registered or if the the framework couldn’t complete the request.

## See Also

### Registering and unregistering for quick switch events

- [`registerForLaunch(onQuickSwitchStateEvents:)`](registerforlaunch(onquickswitchstateevents_)~697b07.md) — Registers the calling app for background launch whenever the device’s quick switch state changes.

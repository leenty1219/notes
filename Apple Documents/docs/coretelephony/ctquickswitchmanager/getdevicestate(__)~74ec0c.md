---
title: "getDeviceState(_:)"
path: /documentation/coretelephony/ctquickswitchmanager/getdevicestate(_:)
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager/getdevicestate(_:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# getDeviceState(_:)

*Instance Method*

Gets the quick switch state of the current device.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
func getDeviceState(_ completionHandler: @escaping @Sendable (CTQuickSwitchState, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
var deviceState: CTQuickSwitchState { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `completionHandler`: A completion handler the framework calls after processing the request. The parameters passed to the completion handler indicate the [`CTQuickSwitchState`](../ctquickswitchstate.md) and an error value that indicates whether the request succeeded, failed, or ended in an unknown state.

## See Also

### Checking the state of a device

- [`getPhoneNumberState(forSuffix:completion:)`](getphonenumberstate(forsuffix_completion_)~fa4d54.md) — Queries the quick switch state for a phone number whose suffix matches the provided phone number suffix.
- [`CTQuickSwitchState`](../ctquickswitchstate.md) — Values that describe a device’s quick switch status.

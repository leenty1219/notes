---
title: "requestPlaybackRestrictionsAuthorization(_:)"
path: /documentation/avfoundation/avplayeritem/requestplaybackrestrictionsauthorization(_:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/requestplaybackrestrictionsauthorization(_:)
kind: method
module: AVFoundation
platforms: "tvOS 13.0+"
---

# requestPlaybackRestrictionsAuthorization(_:)

*Instance Method*

Determines whether this item is subject to parental restrictions, and, if so, prompts the user to enter the restrictions passcode.

**Availability:** tvOS 13.0+

```swift
func requestPlaybackRestrictionsAuthorization(_ completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: tvOS*

```swift
func requestPlaybackRestrictionsAuthorization() async throws -> Bool
```
*Platforms: tvOS*

## Parameters

- `completion`: A callback the system invokes after it makes a determination of parental restrictions.

  - **`isAuthorized`**: A Boolean value that indicates whether the system authorizes the app to play an item.
- **`error`**: An optional error that contains error details if the system encountered an error.

## See Also

### Requesting playback authorization in tvOS

- [`cancelPlaybackRestrictionsAuthorizationRequest()`](cancelplaybackrestrictionsauthorizationrequest().md) — Cancels a pending authorization request and dismisses the passcode entry, if displayed.

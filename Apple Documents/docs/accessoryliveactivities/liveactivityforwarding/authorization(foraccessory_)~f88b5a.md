---
title: "authorization(forAccessory:)"
path: /documentation/accessoryliveactivities/liveactivityforwarding/authorization(foraccessory:)
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/authorization(foraccessory:)
kind: method
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# authorization(forAccessory:)

*Type Method*

Checks whether someone permits the system to forward Live Activities to the given accessory.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
static func authorization(forAccessory accessory: ASAccessory) async throws -> AccessoryAuthorizationResult
```

## Parameters

- `accessory`: The accessory for which to check authorization to forward Live Activities.

## Return Value

The person’s authorization decision for the accessory.

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](../receiving-live-activities-on-an-accessory.md)

## Overview

To determine whether someone permits forwarding Live Activities, call `authorization(forAccessory:)` before configuring your accessory or presenting an interface that relates to Live Activity forwarding.

If you want to ask someone to update their authorization – if they denied or limited Live Activity forwarding – present the system UI that allows people to manage their permission to forward Live Activities by calling [`presentAuthorizationSheet(forAccessory:)`](presentauthorizationsheet(foraccessory_)~5a8b9e.md).

If the result of the query is [`AccessoryAuthorizationResult.undetermined`](../accessoryauthorizationresult/undetermined.md), the system hasn’t presented the authorization UI to the person. For more information about asking for permission for the first time, see [Receiving Live Activity updates and alerts on an accessory](../receiving-live-activities-on-an-accessory.md).

## See Also

### Requesting Live Activity forwarding

- [`init(_:)`](init(__)~00a2b9.md) — Creates an object you use to manage Live Activity forwarding for your accessory.
- [`presentAuthorizationSheet(forAccessory:)`](presentauthorizationsheet(foraccessory_)~5a8b9e.md) — Presents the system UI that allows people to manage their permission to forward Live Activities to an accessory.
- [`featureID`](featureid.md) — A constant you use to configure your data provider extension’s capability to forward Live Activities to your accessory.

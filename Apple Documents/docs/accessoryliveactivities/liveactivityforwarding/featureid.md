---
title: "featureID"
path: /documentation/accessoryliveactivities/liveactivityforwarding/featureid
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/featureid
kind: property
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# featureID

*Type Property*

A constant you use to configure your data provider extension’s capability to forward Live Activities to your accessory.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
static let featureID: String
```

## Overview

This constant’s value is `AccessoryLiveActivities.LiveActivityForwarding`, the string you add to your data provider extension to configure the capability to receive forwarded Live Activities.

## See Also

### Requesting Live Activity forwarding

- [`init(_:)`](init(__)~00a2b9.md) — Creates an object you use to manage Live Activity forwarding for your accessory.
- [`authorization(forAccessory:)`](authorization(foraccessory_)~f88b5a.md) — Checks whether someone permits the system to forward Live Activities to the given accessory.
- [`presentAuthorizationSheet(forAccessory:)`](presentauthorizationsheet(foraccessory_)~5a8b9e.md) — Presents the system UI that allows people to manage their permission to forward Live Activities to an accessory.

---
title: "AccessoryLiveActivity"
path: /documentation/accessoryliveactivities/accessoryliveactivity
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryliveactivity
kind: struct
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryLiveActivity

*Structure*

The details of the Live Activity that iOS forwards to your accessory.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
struct AccessoryLiveActivity
```

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](receiving-live-activities-on-an-accessory.md)

## Topics

### Identifying the activity

- [`activityIdentifier`](accessoryliveactivity/activityidentifier.md) — A string that uniquely identifies the Live Activity.
- [`sourceBundleIdentifier`](accessoryliveactivity/sourcebundleidentifier.md) — The bundle identifier of the app that started the Live Activity.
- [`sourceBundleName`](accessoryliveactivity/sourcebundlename.md) — The name of the app from which the activity content originated.

### Accessing the activity’s state and content

- [`state`](accessoryliveactivity/state.md) — The current state of the activity in its life cycle.
- [`content`](accessoryliveactivity/content-swift.property.md) — The updated content of the forwarded Live Activity.
- [`AccessoryLiveActivity.Content`](accessoryliveactivity/content-swift.struct.md) — The content of an alert for a forwarded Live Activity.

### Accessing the app’s icon

- [`sourceBundleIcon`](accessoryliveactivity/sourcebundleicon.md) — The icon of the app that initiated the Live Activity.
- [`AccessoryLiveActivity.IconFile`](accessoryliveactivity/iconfile.md) — An on-demand reference to the app icon of the app that started the Live Activity.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

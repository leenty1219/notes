---
title: "AccessoryLiveActivity.IconFile"
path: /documentation/accessoryliveactivities/accessoryliveactivity/iconfile
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryliveactivity/iconfile
kind: struct
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryLiveActivity.IconFile

*Structure*

An on-demand reference to the app icon of the app that started the Live Activity.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
struct IconFile
```

## Overview

The system loads the app icon file asynchronously using the [`url`](iconfile/url.md).

## Topics

### Accessing file data

- [`url`](iconfile/url.md) — A URL that locates the icon file’s data.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the app’s icon

- [`sourceBundleIcon`](sourcebundleicon.md) — The icon of the app that initiated the Live Activity.

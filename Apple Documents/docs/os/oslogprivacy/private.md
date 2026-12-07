---
title: "private"
path: /documentation/os/oslogprivacy/private
url: https://developer.apple.com/documentation/os/oslogprivacy/private
kind: property
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# private

*Type Property*

The standard option to always redact the interpolated value.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
static var `private`: OSLogPrivacy { get }
```

## Mentioned in

- [Generating Log Messages from Your Code](../generating-log-messages-from-your-code.md)

## Discussion

When it redacts a value, the system displays a generic string in place of the value. If you want to correlate log messages that contain the same value, use the [`private(mask:)`](private(mask_)~58a51f.md) function to create a structure with the [`OSLogPrivacy.Mask.hash`](mask/hash.md) mask.

## See Also

### Getting the Privacy Options

- [`auto`](auto.md) — The standard option to let the system determine whether to redact or display a value.
- [`public`](public.md) — The standard option to always show the interpolated value.
- [`sensitive`](sensitive.md) — The option to always redact interpolated values that contain sensitive information.

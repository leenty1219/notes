---
title: "sensitive(mask:)"
path: /documentation/os/oslogprivacy/sensitive(mask:)
url: https://developer.apple.com/documentation/os/oslogprivacy/sensitive(mask:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# sensitive(mask:)

*Type Method*

Returns a privacy structure that marks an interpolated value as sensitive, and customizes the display of redacted values.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
static func sensitive(mask: OSLogPrivacy.Mask) -> OSLogPrivacy
```

## Parameters

- `mask`: A mask that determines whether the system replaces a redacted value with a generic string or a string from a hash of the redacted value.

## Return Value

A privacy object that redacts a sensitive value.

## See Also

### Creating a Custom Privacy Mask

- [`auto(mask:)`](auto(mask_)~225a4a.md) — Returns a privacy structure that determines whether to redact or show values according to their type, and customizes the display of redacted values.
- [`private(mask:)`](private(mask_)~58a51f.md) — Returns a privacy structure that marks an interpolated value as private, and customizes the display of redacted values.
- [`OSLogPrivacy.Mask`](mask.md) — A mask that establishes how the system displays a redacted value in a log message.

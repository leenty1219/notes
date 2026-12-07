---
title: "OSLogPrivacy.Mask"
path: /documentation/os/oslogprivacy/mask
url: https://developer.apple.com/documentation/os/oslogprivacy/mask
kind: enum
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# OSLogPrivacy.Mask

*Enumeration*

A mask that establishes how the system displays a redacted value in a log message.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
enum Mask
```

## Topics

### Privacy Mask Options

- [`OSLogPrivacy.Mask.hash`](mask/hash.md) — An option to replace a redacted value with a string that contains a hashed version of the original value.
- [`OSLogPrivacy.Mask.none`](mask/none.md) — An option to replace a redacted value with a generic string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Creating a Custom Privacy Mask

- [`auto(mask:)`](auto(mask_)~225a4a.md) — Returns a privacy structure that determines whether to redact or show values according to their type, and customizes the display of redacted values.
- [`private(mask:)`](private(mask_)~58a51f.md) — Returns a privacy structure that marks an interpolated value as private, and customizes the display of redacted values.
- [`sensitive(mask:)`](sensitive(mask_)~e3f7cb.md) — Returns a privacy structure that marks an interpolated value as sensitive, and customizes the display of redacted values.

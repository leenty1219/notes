---
title: "CTParagraphStyleSetting"
path: /documentation/coretext/ctparagraphstylesetting
url: https://developer.apple.com/documentation/coretext/ctparagraphstylesetting
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTParagraphStyleSetting

*Structure*

This structure is used to alter the paragraph style.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTParagraphStyleSetting
```

## Topics

### Initializers

- [`init(spec:valueSize:value:)`](ctparagraphstylesetting/init(spec_valuesize_value_)~4b1fef.md)

### Instance Properties

- [`spec`](ctparagraphstylesetting/spec.md) — The specifier of the setting. See [`CTParagraphStyleSpecifier`](ctparagraphstylespecifier.md) for possible values.
- [`value`](ctparagraphstylesetting/value.md) — A reference to the value of the setting specified by the `spec` field. The value must be in the proper range for the `spec` value and at least as large as the size specified in `valueSize`.
- [`valueSize`](ctparagraphstylesetting/valuesize.md) — The size of the value pointed to by the `value` field. This value must match the size of the value required by the `CTParagraphStyleSpecifier` set in the `spec` field.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

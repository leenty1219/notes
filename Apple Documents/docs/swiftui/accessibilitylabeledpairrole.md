---
title: "AccessibilityLabeledPairRole"
path: /documentation/swiftui/accessibilitylabeledpairrole
url: https://developer.apple.com/documentation/swiftui/accessibilitylabeledpairrole
kind: enum
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# AccessibilityLabeledPairRole

*Enumeration*

The role of an accessibility element in a label / content pair.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
@frozen enum AccessibilityLabeledPairRole
```

## Topics

### Getting roles

- [`AccessibilityLabeledPairRole.content`](accessibilitylabeledpairrole/content.md) — This element represents the content part of the label / content pair.
- [`AccessibilityLabeledPairRole.label`](accessibilitylabeledpairrole/label.md) — This element represents the label part of the label / content pair.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying labels

- [`accessibilityLabel(_:)`](view/accessibilitylabel(__)~356629.md) — Adds a label to the view that describes its contents.
- [`accessibilityLabel(_:isEnabled:)`](view/accessibilitylabel(__isenabled_)~25c254.md) — Adds a label to the view that describes its contents.
- [`accessibilityLabel(content:)`](view/accessibilitylabel(content_)~03d48b.md) — Adds a label to the view that describes its contents.
- [`accessibilityInputLabels(_:)`](view/accessibilityinputlabels(__)~9c934c.md) — Sets alternate input labels with which users identify a view.
- [`accessibilityInputLabels(_:isEnabled:)`](view/accessibilityinputlabels(__isenabled_)~78420a.md) — Sets alternate input labels with which users identify a view.
- [`accessibilityLabeledPair(role:id:in:)`](view/accessibilitylabeledpair(role_id_in_)~47f264.md) — Pairs an accessibility element representing a label with the element for the matching content.

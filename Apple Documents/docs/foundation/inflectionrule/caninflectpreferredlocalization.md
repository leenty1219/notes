---
title: "canInflectPreferredLocalization"
path: /documentation/foundation/inflectionrule/caninflectpreferredlocalization
url: https://developer.apple.com/documentation/foundation/inflectionrule/caninflectpreferredlocalization
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# canInflectPreferredLocalization

*Type Property*

A Boolean value that indicates whether the rule can inflect the user’s current preferred localization.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var canInflectPreferredLocalization: Bool { get }
```

## Discussion

This value doesn’t change throughout the lifetime of a process.

## See Also

### Determining Availability

- [`canInflect(language:)`](caninflect(language_)~8a2194.md) — Returns a Boolean value that indicates whether the rule can inflect a given language.

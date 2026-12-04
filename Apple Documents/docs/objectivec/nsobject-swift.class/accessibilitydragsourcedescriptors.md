---
title: "accessibilityDragSourceDescriptors"
path: /documentation/objectivec/nsobject-swift.class/accessibilitydragsourcedescriptors
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilitydragsourcedescriptors
kind: property
module: Objective-C Runtime
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# accessibilityDragSourceDescriptors

*Instance Property*

An array of location descriptor objects that you use to define what drags are possible from this element.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
@MainActor var accessibilityDragSourceDescriptors: [UIAccessibilityLocationDescriptor]? { get set }
```

## Discussion

To restore the default automatic behavior for this property, assign or return the default value of `nil`.

> **Note**
>
>  A value of `nil` does not describe the same behavior as the empty array, which specifies that there are no relevant interactions for this element.

## See Also

### Fine-Tuning Drag and Drop

- [`accessibilityDropPointDescriptors`](accessibilitydroppointdescriptors.md) — An array of location descriptor objects that you use to define where drops are possible on this element.

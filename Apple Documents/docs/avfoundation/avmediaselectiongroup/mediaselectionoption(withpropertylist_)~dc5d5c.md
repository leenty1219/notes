---
title: "mediaSelectionOption(withPropertyList:)"
path: /documentation/avfoundation/avmediaselectiongroup/mediaselectionoption(withpropertylist:)
url: https://developer.apple.com/documentation/avfoundation/avmediaselectiongroup/mediaselectionoption(withpropertylist:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# mediaSelectionOption(withPropertyList:)

*Instance Method*

Returns the media selection options that match the given property list.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func mediaSelectionOption(withPropertyList plist: Any) -> AVMediaSelectionOption?
```

## Parameters

- `plist`: A property list previously obtained from an option in the group using [`propertyList()`](../avmediaselectionoption/propertylist().md) (`AVMediaSelectionOption`).

## Return Value

An [`AVMediaSelectionOption`](../avmediaselectionoption.md) object containing the properites passed by `plist`. Returns `nil` when no match is found.

## See Also

### Accessing media selection options

- [`options`](options.md) — A collection of mutually exclusive media selection options
- [`defaultOption`](defaultoption.md) — The default option in the group.

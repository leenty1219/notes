---
title: "filter(withName:)"
path: /documentation/coreimage/cifilterconstructor/filter(withname:)
url: https://developer.apple.com/documentation/coreimage/cifilterconstructor/filter(withname:)
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# filter(withName:)

*Instance Method*

Returns a filter object specified by name.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
func filter(withName name: String) -> CIFilter?
```

## Parameters

- `name`: The name of the requested custom filter.

## Return Value

A [`CIFilter`](../cifilter-swift.class.md) object implementing the custom filter.

## Discussion

Core Image calls this method when a filter is requested by name using the [`CIFilter`](../cifilter-swift.class.md) class method [`init(name:)`](../cifilter-swift.class/init(name_)~532708.md) method (or related methods). Your implementation of this method should provide a new instance of the [`CIFilter`](../cifilter-swift.class.md) subclass for your custom filter.

## See Also

### Related Documentation

- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)

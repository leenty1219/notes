---
title: "load(_:)"
path: /documentation/coreimage/cipluginregistration/load(_:)
url: https://developer.apple.com/documentation/coreimage/cipluginregistration/load(_:)
kind: method
module: Core Image
platforms: "macOS"
---

# load(_:)

*Instance Method*

Loads and initializes an image unit, performing custom tasks as needed.

**Availability:** macOS

```swift
func load(_ host: UnsafeMutableRawPointer!) -> Bool
```

## Parameters

- `host`: Reserved for future use.

## Return Value

Returns `true` if the image unit is successfully initialized

## Discussion

The `load` method is called once by the host to initialize the image unit when the first filter in the image unit is instantiated. The method provides the image unit with an opportunity to perform custom initialization, such as a registration check.

## See Also

### Related Documentation

- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)
- [Image Unit Tutorial](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/ImageUnitTutorial/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004531)

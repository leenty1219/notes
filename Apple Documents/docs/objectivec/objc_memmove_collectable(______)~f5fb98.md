---
title: "objc_memmove_collectable(_:_:_:)"
path: /documentation/objectivec/objc_memmove_collectable(_:_:_:)
url: https://developer.apple.com/documentation/objectivec/objc_memmove_collectable(_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_memmove_collectable(_:_:_:)

*Function*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func objc_memmove_collectable(_ dst: UnsafeMutableRawPointer!, _ src: UnsafeRawPointer!, _ size: Int) -> UnsafeMutableRawPointer!
```

## See Also

### Functions

- [`autoreleasepool(invoking:)`](autoreleasepool(invoking_)~186a99.md)
- [`class_lookupMethod(_:_:)`](class_lookupmethod(____)~ec4d2f.md) *(deprecated)*
- [`class_respondsToMethod(_:_:)`](class_respondstomethod(____)~172df3.md) *(deprecated)*
- [`objc_addExceptionHandler(_:_:)`](objc_addexceptionhandler(____)~db3718.md)
- [`objc_addLoadImageFunc(_:)`](objc_addloadimagefunc(__)~841bf7.md)
- [`objc_assertRegisteredThreadWithCollector()`](objc_assertregisteredthreadwithcollector().md) *(deprecated)*
- [`objc_begin_catch(_:)`](objc_begin_catch(__)~96c3dc.md)
- [`objc_clear_stack(_:)`](objc_clear_stack(__)~7a5869.md) *(deprecated)*
- [`objc_collect(_:)`](objc_collect(__)~fa04dd.md) *(deprecated)*
- [`objc_collectableZone()`](objc_collectablezone().md) *(deprecated)*
- [`objc_collecting_enabled()`](objc_collecting_enabled().md) *(deprecated)*
- [`objc_collectingEnabled()`](objc_collectingenabled().md) *(deprecated)*
- [`objc_end_catch()`](objc_end_catch().md)
- [`objc_enumerateClasses(fromImage:matchingNamePrefix:conformingTo:subclassing:)`](objc_enumerateclasses(fromimage_matchingnameprefix_conformingto_subclassing_)~edb18a.md)
- [`objc_exception_rethrow()`](objc_exception_rethrow().md)

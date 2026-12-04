---
title: "objc_enumerateClasses(fromImage:matchingNamePrefix:conformingTo:subclassing:)"
path: /documentation/objectivec/objc_enumerateclasses(fromimage:matchingnameprefix:conformingto:subclassing:)
url: https://developer.apple.com/documentation/objectivec/objc_enumerateclasses(fromimage:matchingnameprefix:conformingto:subclassing:)
kind: func
module: Objective-C Runtime
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# objc_enumerateClasses(fromImage:matchingNamePrefix:conformingTo:subclassing:)

*Function*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func objc_enumerateClasses(fromImage: ObjCEnumerationImage = .machHeader(#dsohandle), matchingNamePrefix: String? = nil, conformingTo: Protocol? = nil, subclassing: AnyClass? = nil) -> ObjCClassList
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
- [`objc_exception_rethrow()`](objc_exception_rethrow().md)
- [`objc_exception_throw(_:)`](objc_exception_throw(__)~25de3e.md) — Throw a runtime exception. This function is inserted by the compiler where \c @throw would otherwise be.

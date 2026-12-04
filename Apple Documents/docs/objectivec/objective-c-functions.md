---
title: "Objective-C Functions"
path: /documentation/objectivec/objective-c-functions
url: https://developer.apple.com/documentation/objectivec/objective-c-functions
kind: collectionGroup
module: Objective-C Runtime
---

# Objective-C Functions

*API Collection*

## Topics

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
- [`objc_exception_throw(_:)`](objc_exception_throw(__)~25de3e.md) — Throw a runtime exception. This function is inserted by the compiler where \c @throw would otherwise be.
- [`objc_finalizeOnMainThread(_:)`](objc_finalizeonmainthread(__)~da3beb.md) *(deprecated)*
- [`objc_is_finalized(_:)`](objc_is_finalized(__)~e03207.md) *(deprecated)*
- [`objc_memmove_collectable(_:_:_:)`](objc_memmove_collectable(______)~f5fb98.md) *(deprecated)*
- [`objc_registerThreadWithCollector()`](objc_registerthreadwithcollector().md) *(deprecated)*
- [`objc_removeExceptionHandler(_:)`](objc_removeexceptionhandler(__)~40110b.md)
- [`objc_set_collection_ratio(_:)`](objc_set_collection_ratio(__)~4f1bfa.md) *(deprecated)*
- [`objc_set_collection_threshold(_:)`](objc_set_collection_threshold(__)~5fe2fa.md) *(deprecated)*
- [`objc_setCollectionRatio(_:)`](objc_setcollectionratio(__)~600f6b.md) *(deprecated)*
- [`objc_setCollectionThreshold(_:)`](objc_setcollectionthreshold(__)~d4e285.md) *(deprecated)*
- [`objc_setExceptionMatcher(_:)`](objc_setexceptionmatcher(__)~b6c444.md)
- [`objc_setExceptionPreprocessor(_:)`](objc_setexceptionpreprocessor(__)~cd9e0e.md)
- [`objc_setForwardHandler(_:_:)`](objc_setforwardhandler(____)~04bf98.md) — Set the function to be called by objc_msgForward.
- [`objc_setHook_getClass(_:_:)`](objc_sethook_getclass(____)~9f6ed0.md)
- [`objc_setHook_getImageName(_:_:)`](objc_sethook_getimagename(____)~e7e7ff.md)
- [`objc_setHook_lazyClassNamer(_:_:)`](objc_sethook_lazyclassnamer(____)~f1c472.md)
- [`objc_setUncaughtExceptionHandler(_:)`](objc_setuncaughtexceptionhandler(__)~0d17b0.md)
- [`objc_start_collector_thread()`](objc_start_collector_thread().md) *(deprecated)*
- [`objc_startCollectorThread()`](objc_startcollectorthread().md) *(deprecated)*
- [`objc_terminate()`](objc_terminate().md)
- [`objc_unregisterThreadWithCollector()`](objc_unregisterthreadwithcollector().md) *(deprecated)*
- [`object_isClass(_:)`](object_isclass(__)~05fa7c.md)
- [`object_setIvarWithStrongDefault(_:_:_:)`](object_setivarwithstrongdefault(______)~b11b10.md)
- [`protocol_copyPropertyList2(_:_:_:_:)`](protocol_copypropertylist2(________)~df9de2.md)
- [`sel_isMapped(_:)`](sel_ismapped(__)~735376.md) — Identifies a selector as being valid or invalid.

## See Also

### Reference

- [Objective-C Runtime](objective-c-runtime.md) — Describes the macOS Objective-C runtime library support functions and data structures.
- [Objective-C Structures](objective-c-structures.md)
- [Objective-C Constants](objective-c-constants.md)
- [Objective-C Data Types](objective-c-data-types.md)
- [Objective-C Macros](objective-c-macros.md)
- [Objective-C Enumerations](objective-c-enums.md)

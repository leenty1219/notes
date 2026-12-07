---
title: "NSAppleEventManager"
path: /documentation/foundation/nsappleeventmanager
url: https://developer.apple.com/documentation/foundation/nsappleeventmanager
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSAppleEventManager

*Class*

A mechanism for registering handler routines for specific types of Apple events and dispatching events to those handlers.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSAppleEventManager
```

## Overview

Cocoa provides built-in scriptability support that uses scriptability information supplied by an application to automatically convert Apple events into script command objects that perform the desired operation. However, some applications may want to perform more basic Apple event handling, in which an application registers handlers for the Apple events it can process, then calls on the Apple Event Manager to dispatch received Apple events to the appropriate handler. `NSAppleEventManager` supports these mechanisms by providing methods to register and remove handlers and to dispatch Apple events to the appropriate handler, if one exists. For related information, see [How Cocoa Applications Handle Apple Events](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_handle_AEs/SAppsHandleAEs.html#//apple_ref/doc/uid/20001239)

Each application has at most one instance of `NSAppleEventManager`. To obtain a reference to it, you call the class method [`shared()`](nsappleeventmanager/shared().md), which creates the instance if it doesn’t already exist.

For information about the Apple Event Manager, see [Apple Event Manager](../applicationservices/apple_event_manager.md) and Apple Events Programming Guide.

## Topics

### Getting an event manager

- [`shared()`](nsappleeventmanager/shared().md) — Returns the single instance of `NSAppleEventManager`, creating it first if it doesn’t exist.

### Working with event handlers

- [`removeEventHandler(forEventClass:andEventID:)`](nsappleeventmanager/removeeventhandler(foreventclass_andeventid_)~f94635.md) — If an Apple event handler has been registered for the event specified by `eventClass` and `eventID`, removes it.
- [`setEventHandler(_:andSelector:forEventClass:andEventID:)`](nsappleeventmanager/seteventhandler(__andselector_foreventclass_andeventid_)~9ed83a.md) — Registers the Apple event handler specified by `handler` for the event specified by `eventClass` and `eventID`.

### Working with events

- [`dispatchRawAppleEvent(_:withRawReply:handlerRefCon:)`](nsappleeventmanager/dispatchrawappleevent(__withrawreply_handlerrefcon_)~f261ea.md) — Causes the Apple event specified by `theAppleEvent` to be dispatched to the appropriate Apple event handler, if one has been registered by calling [`setEventHandler(_:andSelector:forEventClass:andEventID:)`](nsappleeventmanager/seteventh...

### Suspending and resuming Apple events

- [`appleEvent(forSuspensionID:)`](nsappleeventmanager/appleevent(forsuspensionid_)~7a6fdb.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](nsappleeventmanager/suspendcurrentappleevent().md), returns the descriptor for the event whose handling was suspended.
- [`currentAppleEvent`](nsappleeventmanager/currentappleevent.md) — Returns the descriptor for `currentAppleEvent` if an Apple event is being handled on the current thread.
- [`currentReplyAppleEvent`](nsappleeventmanager/currentreplyappleevent.md) — Returns the corresponding reply event descriptor if an Apple event is being handled on the current thread.
- [`replyAppleEvent(forSuspensionID:)`](nsappleeventmanager/replyappleevent(forsuspensionid_)~067d36.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](nsappleeventmanager/suspendcurrentappleevent().md), returns the corresponding reply event descriptor.
- [`resume(withSuspensionID:)`](nsappleeventmanager/resume(withsuspensionid_)~10048d.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](nsappleeventmanager/suspendcurrentappleevent().md), signal that handling of the suspended event may now continue.
- [`setCurrentAppleEventAndReplyEventWithSuspensionID(_:)`](nsappleeventmanager/setcurrentappleeventandreplyeventwithsuspensionid(__)~7b3801.md) — Given a nonzero `suspensionID` returned by an invocation of [`suspendCurrentAppleEvent()`](nsappleeventmanager/suspendcurrentappleevent().md), sets the values that will be returned by subsequent invocations of [`currentAppleEvent`](nsapp...
- [`suspendCurrentAppleEvent()`](nsappleeventmanager/suspendcurrentappleevent().md) — Suspends the handling of the current event and returns an ID that must be used to resume the handling of the event if an Apple event is being handled on the current thread.
- [`NSAppleEventManager.SuspensionID`](nsappleeventmanager/suspensionid.md) — Identifies an Apple event whose handling has been suspended. Can be used to resume handling of the Apple event.

### Constants

- [NSAppleEvent Timeouts](nsappleevent-timeouts.md) — The following constants should not be used and may eventually be removed.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Apple Event Handling

- [`NSAppleEventDescriptor`](nsappleeventdescriptor.md) — A wrapper for the Apple event descriptor data type.

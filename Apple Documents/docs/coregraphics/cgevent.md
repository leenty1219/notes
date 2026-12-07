---
title: "CGEvent"
path: /documentation/coregraphics/cgevent
url: https://developer.apple.com/documentation/coregraphics/cgevent
kind: class
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGEvent

*Class*

Defines an opaque type that represents a low-level hardware event.

**Availability:** Mac Catalyst, macOS

```swift
class CGEvent
```

## Overview

Low-level hardware events of this type are referred to as Quartz events. A typical event in macOS originates when the user manipulates an input device such as a mouse or a keyboard. The device driver associated with that device, through the I/O Kit, creates a low-level event, puts it in the window server’s event queue, and notifies the window server. The window server creates a Quartz event, annotates the event, and dispatches the event to the appropriate run-loop port of the target process. There the event is picked up by the Carbon Event Manager and forwarded to the event-handling mechanism appropriate to the application environment. You can use event taps to gain access to Quartz events at several different steps in this process.

This opaque type is derived from CFType and inherits the properties that all Core Foundation types have in common. For more information, see [`CFTypeRef`](../corefoundation/cftyperef.md).

## Topics

### Initializers

- [`copy()`](cgevent/copy().md) — Returns a copy of an existing Quartz event.
- [`init(keyboardEventSource:virtualKey:keyDown:)`](cgevent/init(keyboardeventsource_virtualkey_keydown_)~8107dc.md) — Returns a new Quartz keyboard event.
- [`init(mouseEventSource:mouseType:mouseCursorPosition:mouseButton:)`](cgevent/init(mouseeventsource_mousetype_mousecursorposition_mousebutton_)~70e760.md) — Returns a new Quartz mouse event.
- [`init(source:)`](cgevent/init(source_)~329c93.md) — Returns a new Quartz event.
- [`init(withDataAllocator:data:)`](cgevent/init(withdataallocator_data_)~0ce676.md) — Returns a Quartz event created from a flattened data representation of the event.
- [`init(scrollWheelEvent2Source:units:wheelCount:wheel1:wheel2:wheel3:)`](cgevent/init(scrollwheelevent2source_units_wheelcount_wheel1_wheel2_wheel3_)~d34056.md)

### Instance Properties

- [`flags`](cgevent/flags.md) — Returns the event flags of a Quartz event.
- [`location`](cgevent/location.md) — Returns the location of a Quartz mouse event.
- [`timestamp`](cgevent/timestamp.md) — Returns the timestamp of a Quartz event.
- [`type`](cgevent/type.md) — Returns the event type of a Quartz event (left mouse down, for example).
- [`unflippedLocation`](cgevent/unflippedlocation.md) — Returns the location of a Quartz mouse event.
- [`data`](cgevent/data.md)

### Type Properties

- [`typeID`](cgevent/typeid.md) — Returns the type identifier for the opaque type `CGEventRef`.

### Instance Methods

- [`getDoubleValueField(_:)`](cgevent/getdoublevaluefield(__)~219b95.md) — Returns the floating-point value of a field in a Quartz event.
- [`getIntegerValueField(_:)`](cgevent/getintegervaluefield(__)~4be945.md) — Returns the integer value of a field in a Quartz event.
- [`keyboardGetUnicodeString(maxStringLength:actualStringLength:unicodeString:)`](cgevent/keyboardgetunicodestring(maxstringlength_actualstringlength_unicodestring_)~7b1683.md) — Returns the Unicode string associated with a Quartz keyboard event.
- [`keyboardSetUnicodeString(stringLength:unicodeString:)`](cgevent/keyboardsetunicodestring(stringlength_unicodestring_)~ae99db.md) — Sets the Unicode string associated with a Quartz keyboard event.
- [`post(tap:)`](cgevent/post(tap_)~ad2677.md) — Posts a Quartz event into the event stream at a specified location.
- [`postToPSN(processSerialNumber:)`](cgevent/posttopsn(processserialnumber_)~9e8609.md) — Posts a Quartz event into the event stream for a specific application.
- [`postToPid(_:)`](cgevent/posttopid(__)~6d2a3c.md)
- [`setDoubleValueField(_:value:)`](cgevent/setdoublevaluefield(__value_)~020c20.md) — Sets the floating-point value of a field in a Quartz event.
- [`setIntegerValueField(_:value:)`](cgevent/setintegervaluefield(__value_)~ec7004.md) — Sets the integer value of a field in a Quartz event.
- [`setSource(_:)`](cgevent/setsource(__)~0543b5.md) — Sets the event source of a Quartz event.
- [`tapPostEvent(_:)`](cgevent/tappostevent(__)~ae5d63.md) — Posts a Quartz event from an event tap into the event stream.

### Type Methods

- [`tapCreate(tap:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreate(tap_place_options_eventsofinterest_callback_userinfo_)~ef97fb.md) — Creates an event tap.
- [`tapCreateForPSN(processSerialNumber:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreateforpsn(processserialnumber_place_options_eventsofinterest_callback_userinfo_)~a7506a.md) — Creates an event tap for a specified process.
- [`tapCreateForPid(pid:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreateforpid(pid_place_options_eventsofinterest_callback_userinfo_)~1eba77.md)
- [`tapEnable(tap:enable:)`](cgevent/tapenable(tap_enable_)~0231d3.md) — Enables or disables an event tap.
- [`tapIsEnabled(tap:)`](cgevent/tapisenabled(tap_)~7999a0.md) — Returns a Boolean value indicating whether an event tap is enabled.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Data Types

- [`CGButtonCount`](cgbuttoncount.md) — Represents the number of buttons being set in a synthetic mouse event.
- [`CGCharCode`](cgcharcode.md) — Represents a character generated by pressing one or more keys on a keyboard.
- [`CGDirectDisplayID`](cgdirectdisplayid.md) — A unique identifier for an attached display.
- [`CGDisplayBlendFraction`](cgdisplayblendfraction.md) — The percentage of blend color used in a fade operation.
- [`CGDisplayConfigRef`](cgdisplayconfigref.md) — A reference to a display configuration transaction.
- [`CGDisplayCount`](cgdisplaycount.md) — The number of displays in various lists. *(deprecated)*
- [`CGDisplayErr`](cgdisplayerr.md) — A uniform type for result codes returned by functions in Quartz Display Services. *(deprecated)*
- [`CGDisplayFadeInterval`](cgdisplayfadeinterval.md) — The duration in seconds of a fade operation or a fade hardware reservation.
- [`CGDisplayFadeReservationToken`](cgdisplayfadereservationtoken.md) — A token issued by Quartz when reserving one or more displays for a fade operation during a specified interval.
- [`CGDisplayMode`](cgdisplaymode.md) — A reference to a display mode object.
- [`CGDisplayReconfigurationCallBack`](cgdisplayreconfigurationcallback.md) — A client-supplied callback function that’s invoked whenever the configuration of a local display is changed.
- [`CGDisplayReservationInterval`](cgdisplayreservationinterval.md) — The time interval for a fade reservation.
- [`CGDisplayStream`](cgdisplaystream.md) — A reference to a display stream object.
- [`CGDisplayStreamFrameAvailableHandler`](cgdisplaystreamframeavailablehandler.md) — A block called when a data stream has a new frame event to process.
- [`CGDisplayStreamUpdate`](cgdisplaystreamupdate.md) — A reference to frame update’s metadata.

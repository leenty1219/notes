---
title: "Quartz Event Services"
path: /documentation/coregraphics/quartz-event-services
url: https://developer.apple.com/documentation/coregraphics/quartz-event-services
kind: collectionGroup
module: Core Graphics
---

# Quartz Event Services

*API Collection*

Provides features for managing *event taps*—filters for observing and altering the stream of low-level user input events in macOS.

## Overview

Event taps make it possible to monitor and filter input events from several points within the system, prior to their delivery to a foreground application. Event taps complement and extend the capabilities of the Carbon event monitor mechanism, which allows an application to observe input events delivered to other processes.

Event taps are designed to serve as a Section 508 enabling technology. For example, consider a software system to assist a person with language impairments, designed to perform keyboard filtering with spoken review. Such a system could use an event tap to monitor all keystrokes, perform dictionary checks and matches, and recite the assembled word back to the user on detection of a word break in the input stream. If acceptable to the user, as indicated by an additional input keystroke or other gesture, the events would be posted into the system for delivery to the foreground application.

Introduced in OS X version 10.4, event taps provide functionality similar to the Win32 functions `SetWinEventHook` when used to establish an out-of-context event hook, and `SendInput`. Quartz Event Services also includes an older set of event-related functions declared in the file `CGRemoteOperation.h`. These functions are still supported, but they are not recommended for new development.

## Topics

### Working With Events

- [`typeID`](cgevent/typeid.md) — Returns the type identifier for the opaque type `CGEventRef`.
- [`init(source:)`](cgevent/init(source_)~329c93.md) — Returns a new Quartz event.
- [`init(withDataAllocator:data:)`](cgevent/init(withdataallocator_data_)~0ce676.md) — Returns a Quartz event created from a flattened data representation of the event.
- [`init(mouseEventSource:mouseType:mouseCursorPosition:mouseButton:)`](cgevent/init(mouseeventsource_mousetype_mousecursorposition_mousebutton_)~70e760.md) — Returns a new Quartz mouse event.
- [`init(keyboardEventSource:virtualKey:keyDown:)`](cgevent/init(keyboardeventsource_virtualkey_keydown_)~8107dc.md) — Returns a new Quartz keyboard event.
- [`copy()`](cgevent/copy().md) — Returns a copy of an existing Quartz event.
- [`init(event:)`](cgeventsource/init(event_)~32183c.md) — Returns a Quartz event source created from an existing Quartz event.
- [`setSource(_:)`](cgevent/setsource(__)~0543b5.md) — Sets the event source of a Quartz event.
- [`type`](cgevent/type.md) — Returns the event type of a Quartz event (left mouse down, for example).
- [`timestamp`](cgevent/timestamp.md) — Returns the timestamp of a Quartz event.
- [`location`](cgevent/location.md) — Returns the location of a Quartz mouse event.
- [`unflippedLocation`](cgevent/unflippedlocation.md) — Returns the location of a Quartz mouse event.
- [`flags`](cgevent/flags.md) — Returns the event flags of a Quartz event.
- [`keyboardGetUnicodeString(maxStringLength:actualStringLength:unicodeString:)`](cgevent/keyboardgetunicodestring(maxstringlength_actualstringlength_unicodestring_)~7b1683.md) — Returns the Unicode string associated with a Quartz keyboard event.
- [`keyboardSetUnicodeString(stringLength:unicodeString:)`](cgevent/keyboardsetunicodestring(stringlength_unicodestring_)~ae99db.md) — Sets the Unicode string associated with a Quartz keyboard event.
- [`getIntegerValueField(_:)`](cgevent/getintegervaluefield(__)~4be945.md) — Returns the integer value of a field in a Quartz event.
- [`setIntegerValueField(_:value:)`](cgevent/setintegervaluefield(__value_)~ec7004.md) — Sets the integer value of a field in a Quartz event.
- [`getDoubleValueField(_:)`](cgevent/getdoublevaluefield(__)~219b95.md) — Returns the floating-point value of a field in a Quartz event.
- [`setDoubleValueField(_:value:)`](cgevent/setdoublevaluefield(__value_)~020c20.md) — Sets the floating-point value of a field in a Quartz event.

### Working With Event Taps

- [`tapCreate(tap:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreate(tap_place_options_eventsofinterest_callback_userinfo_)~ef97fb.md) — Creates an event tap.
- [`tapCreateForPSN(processSerialNumber:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreateforpsn(processserialnumber_place_options_eventsofinterest_callback_userinfo_)~a7506a.md) — Creates an event tap for a specified process.
- [`tapEnable(tap:enable:)`](cgevent/tapenable(tap_enable_)~0231d3.md) — Enables or disables an event tap.
- [`tapIsEnabled(tap:)`](cgevent/tapisenabled(tap_)~7999a0.md) — Returns a Boolean value indicating whether an event tap is enabled.
- [`tapPostEvent(_:)`](cgevent/tappostevent(__)~ae5d63.md) — Posts a Quartz event from an event tap into the event stream.
- [`post(tap:)`](cgevent/post(tap_)~ad2677.md) — Posts a Quartz event into the event stream at a specified location.
- [`postToPSN(processSerialNumber:)`](cgevent/posttopsn(processserialnumber_)~9e8609.md) — Posts a Quartz event into the event stream for a specific application.
- [`CGGetEventTapList(_:_:_:)`](cggeteventtaplist(______)~9ba1af.md) — Gets a list of currently installed event taps.

### Working With Event Sources

- [`typeID`](cgeventsource/typeid.md) — Returns the type identifier for the opaque type `CGEventSourceRef`.
- [`init(stateID:)`](cgeventsource/init(stateid_)~59fee6.md) — Returns a Quartz event source created with a specified source state.
- [`keyboardType`](cgeventsource/keyboardtype.md) — Returns the keyboard type to be used with a Quartz event source.
- [`sourceStateID`](cgeventsource/sourcestateid.md) — Returns the source state associated with a Quartz event source.
- [`buttonState(_:button:)`](cgeventsource/buttonstate(__button_)~9d6145.md) — Returns a Boolean value indicating the current button state of a Quartz event source.
- [`keyState(_:key:)`](cgeventsource/keystate(__key_)~78b4de.md) — Returns a Boolean value indicating the current keyboard state of a Quartz event source.
- [`flagsState(_:)`](cgeventsource/flagsstate(__)~38285d.md) — Returns the current flags of a Quartz event source.
- [`secondsSinceLastEventType(_:eventType:)`](cgeventsource/secondssincelasteventtype(__eventtype_)~54f7c1.md) — Returns the elapsed time since the last event for a Quartz event source.
- [`counterForEventType(_:eventType:)`](cgeventsource/counterforeventtype(__eventtype_)~a3acb1.md) — Returns a count of events of a given type seen since the window server started.
- [`userData`](cgeventsource/userdata.md) — Returns the 64-bit user-specified data for a Quartz event source.
- [`getLocalEventsFilterDuringSuppressionState(_:)`](cgeventsource/getlocaleventsfilterduringsuppressionstate(__)~8ab5f3.md) — Returns the mask that indicates which classes of local hardware events are enabled during event suppression.
- [`setLocalEventsFilterDuringSuppressionState(_:state:)`](cgeventsource/setlocaleventsfilterduringsuppressionstate(__state_)~f0be35.md) — Sets the mask that indicates which classes of local hardware events are enabled during event suppression.
- [`localEventsSuppressionInterval`](cgeventsource/localeventssuppressioninterval.md) — Returns the interval that local hardware events may be suppressed following the posting of a Quartz event.
- [`pixelsPerLine`](cgeventsource/pixelsperline.md) — Gets the scale of pixels per line in a scrolling event source.

### Callbacks

- [`CGEventTapCallBack`](cgeventtapcallback.md) — A client-supplied callback function that’s invoked whenever an associated event tap receives a Quartz event.

### Data Types

- [`CGButtonCount`](cgbuttoncount.md) — Represents the number of buttons being set in a synthetic mouse event.
- [`CGCharCode`](cgcharcode.md) — Represents a character generated by pressing one or more keys on a keyboard.
- [`CGEventMask`](cgeventmask.md) — Defines a mask that identifies the set of Quartz events to be observed in an event tap.
- [`CGEvent`](cgevent.md) — Defines an opaque type that represents a low-level hardware event.
- [`CGEventSourceKeyboardType`](cgeventsourcekeyboardtype.md) — Defines a code that represents the type of keyboard used with a specified event source.
- [`CGEventSource`](cgeventsource.md) — Defines an opaque type that represents the source of a Quartz event.
- [`CGEventTapInformation`](cgeventtapinformation.md) — Defines the structure used to report information about event taps.
- [`CGEventTapProxy`](cgeventtapproxy.md) — Defines an opaque type that represents state within the client application that’s associated with an event tap.
- [`CGEventTimestamp`](cgeventtimestamp.md) — Defines the elapsed time in nanoseconds since startup that a Quartz event occurred.
- [`CGKeyCode`](cgkeycode.md) — Represents the virtual key codes used in keyboard events.
- [`CGWheelCount`](cgwheelcount.md) — Represents the number of wheels being set in a scroll wheel event.

### Constants

- [`CGEventField`](cgeventfield.md) — Constants used as keys to access specialized fields in low-level events.
- [`CGEventFilterMask`](cgeventfiltermask.md) — Specify masks for classes of low-level events that can be filtered during event suppression states.
- [`CGEventFlags`](cgeventflags.md) — Constants that indicate the modifier key state at the time an event is created, as well as other event-related states.
- [`CGEventSourceStateID`](cgeventsourcestateid.md) — Constants that specify the possible source states of an event source.
- [Event Source Token](event-source-token.md) — Specifies any input event type.
- [`CGEventSuppressionState`](cgeventsuppressionstate.md) — Specify the event suppression states that can occur after posting an event.
- [`CGEventTapLocation`](cgeventtaplocation.md) — Constants that specify possible tapping points for events.
- [`CGEventTapOptions`](cgeventtapoptions.md) — Constants that specify whether a new event tap is an active filter or a passive listener.
- [`CGEventTapPlacement`](cgeventtapplacement.md) — Constants that specify where a new event tap is inserted into the list of active event taps.
- [`CGEventType`](cgeventtype.md) — Constants that specify the different types of input events.
- [Event Type Mask](event-type-mask.md) — Specifies an event mask that represents all event types.
- [`CGMouseButton`](cgmousebutton.md) — Constants that specify buttons on a one, two, or three-button mouse.
- [`CGEventMouseSubtype`](cgeventmousesubtype.md) — Constants used with the [`CGEventField.mouseEventSubtype`](cgeventfield/mouseeventsubtype.md) event field.
- [`CGScrollEventUnit`](cgscrolleventunit.md) — Constants that specify the unit of measurement for a scrolling event.

### Deprecated Functions

- [`CGPostKeyboardEvent(_:_:_:)`](cgpostkeyboardevent(______)~370f51.md) — Synthesizes a low-level keyboard event on the local machine. *(deprecated)*
- [`CGEnableEventStateCombining(_:)`](cgenableeventstatecombining(__)~3ef383.md) — Enables or disables the merging of actual key and mouse state with the application-specified state in a synthetic event. *(deprecated)*
- [`CGInhibitLocalEvents(_:)`](cginhibitlocalevents(__)~3b151e.md) — Turns off local hardware events in the current session. *(deprecated)*
- [`CGSetLocalEventsFilterDuringSuppressionState(_:_:)`](cgsetlocaleventsfilterduringsuppressionstate(____)~5bdaeb.md) — Filters local hardware events from the keyboard and mouse during the short interval after a synthetic event is posted. *(deprecated)*
- [`CGSetLocalEventsSuppressionInterval(_:)`](cgsetlocaleventssuppressioninterval(__)~522fbd.md) — Sets the time interval in seconds that local hardware events are suppressed after posting a synthetic event. *(deprecated)*

## See Also

### Services

- [Quartz Display Services](quartz-display-services.md) — Provides direct access to features in the macOS window server for configuring and controlling display hardware.
- [Quartz Window Services](quartz-window-services.md) — Provides information about the windows managed by the macOS window server.

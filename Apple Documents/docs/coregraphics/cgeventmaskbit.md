---
title: "CGEventMaskBit"
path: /documentation/coregraphics/cgeventmaskbit
url: https://developer.apple.com/documentation/coregraphics/cgeventmaskbit
kind: macro
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGEventMaskBit

*Macro*

Generates an event mask for a single type of event.

**Availability:** Mac Catalyst, macOS

```occ
#define CGEventMaskBit(eventType)
```

## Parameters

- `eventType`: An event type constant. Pass one of the constants listed in [`CGEventType`](cgeventtype.md).

## Return Value

An event mask that represents the specified event.

## Discussion

This macro converts an event type constant into a mask. You can use this mask to specify that an event tap should observe the event. For more information, see [`CGEventMask`](cgeventmask.md).

## See Also

### Working With Event Taps

- [`tapCreate(tap:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreate(tap_place_options_eventsofinterest_callback_userinfo_)~ef97fb.md) — Creates an event tap.
- [`tapCreateForPSN(processSerialNumber:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreateforpsn(processserialnumber_place_options_eventsofinterest_callback_userinfo_)~a7506a.md) — Creates an event tap for a specified process.
- [`tapEnable(tap:enable:)`](cgevent/tapenable(tap_enable_)~0231d3.md) — Enables or disables an event tap.
- [`tapIsEnabled(tap:)`](cgevent/tapisenabled(tap_)~7999a0.md) — Returns a Boolean value indicating whether an event tap is enabled.
- [`tapPostEvent(_:)`](cgevent/tappostevent(__)~ae5d63.md) — Posts a Quartz event from an event tap into the event stream.
- [`post(tap:)`](cgevent/post(tap_)~ad2677.md) — Posts a Quartz event into the event stream at a specified location.
- [`postToPSN(processSerialNumber:)`](cgevent/posttopsn(processserialnumber_)~9e8609.md) — Posts a Quartz event into the event stream for a specific application.
- [`CGGetEventTapList(_:_:_:)`](cggeteventtaplist(______)~9ba1af.md) — Gets a list of currently installed event taps.

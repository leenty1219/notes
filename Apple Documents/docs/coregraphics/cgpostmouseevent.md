---
title: "CGPostMouseEvent"
path: /documentation/coregraphics/cgpostmouseevent
url: https://developer.apple.com/documentation/coregraphics/cgpostmouseevent
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.6)"
---

# CGPostMouseEvent

*Function*

Synthesizes a low-level mouse-button event on the local machine.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.6)

```occ
extern CGError CGPostMouseEvent(CGPoint mouseCursorPosition, boolean_t updateMouseCursorPosition, CGButtonCount buttonCount, boolean_t mouseButtonDown, ...);
```

### Parameters

- **mouseCursorPosition**: The new coordinates of the mouse in global display space.
- **updateMouseCursorPosition**: Pass `true` if the on-screen cursor should be moved to the location specified in the `mouseCursorPosition` parameter; otherwise, pass `false`.
- **buttonCount**: The number of mouse buttons, up to a maximum of 32.
- **mouseButtonDown**: Pass `true` to specify that the primary or left mouse button is down; otherwise, pass `false`.
- **…**: Zero or more Boolean values that specify whether the remaining mouse buttons are down (`true`) or up (`false`). The second value, if any, should specify the state of the secondary mouse button (right). A third value would specify the state of the center button, and the remaining buttons would be in USB device order.

### Returns

A result code. See the result codes described in [Quartz Display Services](quartz-display-services.md).

## Discussion

Based on the arguments you pass to this function, the function generates the appropriate mouse-down, mouse-up, mouse-move, or mouse-drag events by comparing the new state with the current state.

This function is not recommended for general use because of undocumented special cases and undesirable side effects. The recommended replacement for this function is [`init(mouseEventSource:mouseType:mouseCursorPosition:mouseButton:)`](cgevent/init(mouseeventsource_mousetype_mousecursorposition_mousebutton_)~70e760.md), which allows you to create a mouse event and customize the event before posting it to the event system.

## See Also

### Functions

- [`CGAcquireDisplayFadeReservation(_:_:)`](cgacquiredisplayfadereservation(____)~ba5fe3.md) — Reserves the fade hardware for a specified time interval.
- [`CGAssociateMouseAndMouseCursorPosition(_:)`](cgassociatemouseandmousecursorposition(__)~1e47c5.md) — Connects or disconnects the mouse and cursor while an application is in the foreground.
- [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) — Begins a new set of display configuration changes.
- [`CGCancelDisplayConfiguration(_:)`](cgcanceldisplayconfiguration(__)~05ea8c.md) — Cancels a set of display configuration changes.
- [`CGCaptureAllDisplays()`](cgcapturealldisplays().md) — Obtains exclusive use of all active displays, preventing other applications and system services from using the display or changing its configuration.
- [`CGCaptureAllDisplaysWithOptions(_:)`](cgcapturealldisplayswithoptions(__)~114098.md) — Captures all attached displays, using the specified options.
- [`CGColorConversionInfoCreateFromList`](cgcolorconversioninfocreatefromlist.md) — Creates a conversion between an arbitrary number of specified color spaces.
- [`CGCompleteDisplayConfiguration(_:_:)`](cgcompletedisplayconfiguration(____)~0daea9.md) — Completes a set of display configuration changes.
- [`CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)`](cgconfiguredisplayfadeeffect(____________)~8706db.md) — Modifies the settings of the built-in fade effect that occurs during a display configuration.
- [`CGConfigureDisplayMirrorOfDisplay(_:_:_:)`](cgconfiguredisplaymirrorofdisplay(______)~78c2aa.md) — Changes the configuration of a mirroring set.
- [`CGConfigureDisplayMode(_:_:_:)`](cgconfiguredisplaymode(______)~192624.md) — Configures the display mode of a display. *(deprecated)*
- [`CGConfigureDisplayOrigin(_:_:_:_:)`](cgconfiguredisplayorigin(________)~c94243.md) — Configures the origin of a display relative to the global display coordinate space.
- [`CGConfigureDisplayStereoOperation(_:_:_:_:)`](cgconfiguredisplaystereooperation(________)~f68ebd.md) — Enables or disables stereo operation for a display, as part of a display configuration.
- [`CGConfigureDisplayWithDisplayMode(_:_:_:_:)`](cgconfiguredisplaywithdisplaymode(________)~f81b74.md) — Configures the display mode of a display.
- [`CGContextDrawPDFDocument`](cgcontextdrawpdfdocument.md) *(deprecated)*

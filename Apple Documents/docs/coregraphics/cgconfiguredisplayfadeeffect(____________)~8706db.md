---
title: "CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)"
path: /documentation/coregraphics/cgconfiguredisplayfadeeffect(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgconfiguredisplayfadeeffect(_:_:_:_:_:_:)
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.2+"
---

# CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)

*Function*

Modifies the settings of the built-in fade effect that occurs during a display configuration.

**Availability:** Mac Catalyst 13.1+, macOS 10.2+

```swift
func CGConfigureDisplayFadeEffect(_ config: CGDisplayConfigRef?, _ fadeOutSeconds: CGDisplayFadeInterval, _ fadeInSeconds: CGDisplayFadeInterval, _ fadeRed: Float, _ fadeGreen: Float, _ fadeBlue: Float) -> CGError
```

## Parameters

- `config`: A display configuration, acquired by calling [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md).
- `fadeOutSeconds`: The time, in seconds, to fade from the normal display to the specified fade color. The fade out is completed before the display configuration is changed. If the interval is 0, Quartz applies the color immediately.
- `fadeInSeconds`: The time, in seconds, to return from the specified fade color to the normal display. The fade-in is run asynchronously after the display configuration is changed.
- `fadeRed`: An intensity value in the interval [0, 1] that represents the red component of the desired blend color.
- `fadeGreen`: An intensity value in the interval [0, 1] that represents the green component of the desired blend color.
- `fadeBlue`: An intensity value in the interval [0, 1] that represents the blue component of the desired blend color.

## Return Value

A result code. See `Core Graphics Data Types and Constants`.

## Discussion

This function provides a way to customize the built-in fade effect that Quartz performs when displays are reconfigured. The default time settings for this fade effect are 0.3 seconds to fade out, and 0.5 seconds to fade back in. The default fade color is French Blue for a normal desktop, and black for a captured display.

Before using this function, you need to call [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) to acquire the display configuration token for the desired display. No fade reservation is needed—when you call [`CGCompleteDisplayConfiguration(_:_:)`](cgcompletedisplayconfiguration(____)~0daea9.md), Quartz reserves the fade hardware (assuming it is available) and performs the fade.

Calling this function modifies the fade behavior for a single display configuration and has no permanent effect.

## See Also

### Functions

- [`CGAcquireDisplayFadeReservation(_:_:)`](cgacquiredisplayfadereservation(____)~ba5fe3.md) — Reserves the fade hardware for a specified time interval.
- [`CGAssociateMouseAndMouseCursorPosition(_:)`](cgassociatemouseandmousecursorposition(__)~1e47c5.md) — Connects or disconnects the mouse and cursor while an application is in the foreground.
- [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) — Begins a new set of display configuration changes.
- [`CGCancelDisplayConfiguration(_:)`](cgcanceldisplayconfiguration(__)~05ea8c.md) — Cancels a set of display configuration changes.
- [`CGCaptureAllDisplays()`](cgcapturealldisplays().md) — Obtains exclusive use of all active displays, preventing other applications and system services from using the display or changing its configuration.
- [`CGCaptureAllDisplaysWithOptions(_:)`](cgcapturealldisplayswithoptions(__)~114098.md) — Captures all attached displays, using the specified options.
- [`CGCompleteDisplayConfiguration(_:_:)`](cgcompletedisplayconfiguration(____)~0daea9.md) — Completes a set of display configuration changes.
- [`CGConfigureDisplayMirrorOfDisplay(_:_:_:)`](cgconfiguredisplaymirrorofdisplay(______)~78c2aa.md) — Changes the configuration of a mirroring set.
- [`CGConfigureDisplayMode(_:_:_:)`](cgconfiguredisplaymode(______)~192624.md) — Configures the display mode of a display. *(deprecated)*
- [`CGConfigureDisplayOrigin(_:_:_:_:)`](cgconfiguredisplayorigin(________)~c94243.md) — Configures the origin of a display relative to the global display coordinate space.
- [`CGConfigureDisplayStereoOperation(_:_:_:_:)`](cgconfiguredisplaystereooperation(________)~f68ebd.md) — Enables or disables stereo operation for a display, as part of a display configuration.
- [`CGConfigureDisplayWithDisplayMode(_:_:_:_:)`](cgconfiguredisplaywithdisplaymode(________)~f81b74.md) — Configures the display mode of a display.
- [`CGCursorIsDrawnInFramebuffer()`](cgcursorisdrawninframebuffer().md) — Returns a Boolean value indicating whether the mouse cursor is drawn in framebuffer memory. *(deprecated)*
- [`CGCursorIsVisible()`](cgcursorisvisible().md) — Returns a Boolean value indicating whether the mouse cursor is visible. *(deprecated)*
- [`CGDirectDisplayCopyCurrentMetalDevice(_:)`](cgdirectdisplaycopycurrentmetaldevice(__)~fda5e3.md) — Returns the GPU device instance that’s currently driving a display.

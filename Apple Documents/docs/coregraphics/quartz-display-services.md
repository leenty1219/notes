---
title: "Quartz Display Services"
path: /documentation/coregraphics/quartz-display-services
url: https://developer.apple.com/documentation/coregraphics/quartz-display-services
kind: collectionGroup
module: Core Graphics
---

# Quartz Display Services

*API Collection*

Provides direct access to features in the macOS window server for configuring and controlling display hardware.

## Overview

You can use Quartz Display Services to:

- Examine and change display mode properties such as width, height, and pixel depth
- Configure a set of displays in a single operation
- Capture one or more displays for exclusive use
- Stream the contents of a display
- Perform fade effects
- Activate display mirroring
- Configure gamma color correction tables
- Receive notification of screen update operations

## Topics

### Finding Displays

- [`CGMainDisplayID()`](cgmaindisplayid().md) — Returns the display ID of the main display.
- [`CGGetOnlineDisplayList(_:_:_:)`](cggetonlinedisplaylist(______)~2505e3.md) — Provides a list of displays that are online (active, mirrored, or sleeping).
- [`CGGetActiveDisplayList(_:_:_:)`](cggetactivedisplaylist(______)~582f15.md) — Provides a list of displays that are active for drawing.
- [`CGGetDisplaysWithOpenGLDisplayMask(_:_:_:_:)`](cggetdisplayswithopengldisplaymask(________)~66a626.md) — Provides a list of displays that corresponds to the bits set in an OpenGL display mask.
- [`CGGetDisplaysWithPoint(_:_:_:_:)`](cggetdisplayswithpoint(________)~c99a64.md) — Provides a list of online displays with bounds that include the specified point.
- [`CGGetDisplaysWithRect(_:_:_:_:)`](cggetdisplayswithrect(________)~d285f9.md) — Gets a list of online displays with bounds that intersect the specified rectangle.
- [`CGOpenGLDisplayMaskToDisplayID(_:)`](cgopengldisplaymasktodisplayid(__)~b1008d.md) — Maps an OpenGL display mask to a display ID.
- [`CGDisplayIDToOpenGLDisplayMask(_:)`](cgdisplayidtoopengldisplaymask(__)~5f397f.md) — Maps a display ID to an OpenGL display mask.

### Capturing and Releasing Displays

- [`CGDisplayCapture(_:)`](cgdisplaycapture(__)~2cd233.md) — Obtains exclusive use of a display, preventing other applications and system services from using the display or changing its configuration.
- [`CGDisplayCaptureWithOptions(_:_:)`](cgdisplaycapturewithoptions(____)~d9d4d6.md) — Obtains exclusive use of a display for an application using the options you specify.
- [`CGDisplayRelease(_:)`](cgdisplayrelease(__)~0a37b0.md) — Releases a captured display.
- [`CGDisplayIsCaptured(_:)`](cgdisplayiscaptured(__)~deabab.md) — Returns a Boolean value indicating whether a display is captured. *(deprecated)*
- [`CGCaptureAllDisplays()`](cgcapturealldisplays().md) — Obtains exclusive use of all active displays, preventing other applications and system services from using the display or changing its configuration.
- [`CGCaptureAllDisplaysWithOptions(_:)`](cgcapturealldisplayswithoptions(__)~114098.md) — Captures all attached displays, using the specified options.
- [`CGReleaseAllDisplays()`](cgreleasealldisplays().md) — Releases all captured displays.
- [`CGShieldingWindowID(_:)`](cgshieldingwindowid(__)~17555e.md) — Returns the window ID of the shield window for a captured display.
- [`CGShieldingWindowLevel()`](cgshieldingwindowlevel().md) — Returns the window level of the shield window for a captured display.
- [`CGDisplayGetDrawingContext(_:)`](cgdisplaygetdrawingcontext(__)~315ceb.md) — Returns a graphics context suitable for drawing to a captured display.

### Configuring Displays

- [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) — Begins a new set of display configuration changes.
- [`CGCancelDisplayConfiguration(_:)`](cgcanceldisplayconfiguration(__)~05ea8c.md) — Cancels a set of display configuration changes.
- [`CGCompleteDisplayConfiguration(_:_:)`](cgcompletedisplayconfiguration(____)~0daea9.md) — Completes a set of display configuration changes.
- [`CGConfigureDisplayMirrorOfDisplay(_:_:_:)`](cgconfiguredisplaymirrorofdisplay(______)~78c2aa.md) — Changes the configuration of a mirroring set.
- [`CGConfigureDisplayMode(_:_:_:)`](cgconfiguredisplaymode(______)~192624.md) — Configures the display mode of a display. *(deprecated)*
- [`CGConfigureDisplayOrigin(_:_:_:_:)`](cgconfiguredisplayorigin(________)~c94243.md) — Configures the origin of a display relative to the global display coordinate space.
- [`CGRestorePermanentDisplayConfiguration()`](cgrestorepermanentdisplayconfiguration().md) — Restores the permanent display configuration settings for the current user.
- [`CGConfigureDisplayStereoOperation(_:_:_:_:)`](cgconfiguredisplaystereooperation(________)~f68ebd.md) — Enables or disables stereo operation for a display, as part of a display configuration.
- [`CGDisplaySetStereoOperation(_:_:_:_:)`](cgdisplaysetstereooperation(________)~345760.md) — Immediately enables or disables stereo operation for a display.
- [`CGConfigureDisplayWithDisplayMode(_:_:_:_:)`](cgconfiguredisplaywithdisplaymode(________)~f81b74.md) — Configures the display mode of a display.

### Getting the Display Configuration

- [`CGDisplayCopyColorSpace(_:)`](cgdisplaycopycolorspace(__)~b3b45a.md) — Returns the color space for a display.
- [`CGDisplayIOServicePort(_:)`](cgdisplayioserviceport(__)~404a8f.md) — Returns the I/O Kit service port of the specified display. *(deprecated)*
- [`CGDisplayIsActive(_:)`](cgdisplayisactive(__)~89b4ee.md) — Returns a Boolean value indicating whether a display is active.
- [`CGDisplayIsAlwaysInMirrorSet(_:)`](cgdisplayisalwaysinmirrorset(__)~7bb813.md) — Returns a Boolean value indicating whether a display is always in a mirroring set.
- [`CGDisplayIsAsleep(_:)`](cgdisplayisasleep(__)~926ed9.md) — Returns a Boolean value indicating whether a display is sleeping (and is therefore not drawable).
- [`CGDisplayIsBuiltin(_:)`](cgdisplayisbuiltin(__)~baee5a.md) — Returns a Boolean value indicating whether a display is built-in, such as the internal display in portable systems.
- [`CGDisplayIsInHWMirrorSet(_:)`](cgdisplayisinhwmirrorset(__)~b7d944.md) — Returns a Boolean value indicating whether a display is in a hardware mirroring set.
- [`CGDisplayIsInMirrorSet(_:)`](cgdisplayisinmirrorset(__)~9a4adc.md) — Returns a Boolean value indicating whether a display is in a mirroring set.
- [`CGDisplayIsMain(_:)`](cgdisplayismain(__)~cd8e87.md) — Returns a Boolean value indicating whether a display is the main display.
- [`CGDisplayIsOnline(_:)`](cgdisplayisonline(__)~4b6a9b.md) — Returns a Boolean value indicating whether a display is connected or online.
- [`CGDisplayIsStereo(_:)`](cgdisplayisstereo(__)~c78f07.md) — Returns a Boolean value indicating whether a display is running in a stereo graphics mode.
- [`CGDisplayMirrorsDisplay(_:)`](cgdisplaymirrorsdisplay(__)~a0cc98.md) — For a secondary display in a mirroring set, returns the primary display.
- [`CGDisplayModelNumber(_:)`](cgdisplaymodelnumber(__)~f17267.md) — Returns the model number of a display monitor.
- [`CGDisplayPrimaryDisplay(_:)`](cgdisplayprimarydisplay(__)~4a969f.md) — Returns the primary display in a hardware mirroring set.
- [`CGDisplayRotation(_:)`](cgdisplayrotation(__)~b7b6c2.md) — Returns the rotation angle of a display in degrees.
- [`CGDisplayScreenSize(_:)`](cgdisplayscreensize(__)~4f3151.md) — Returns the width and height of a display in millimeters.
- [`CGDisplaySerialNumber(_:)`](cgdisplayserialnumber(__)~a95083.md) — Returns the serial number of a display monitor.
- [`CGDisplayUnitNumber(_:)`](cgdisplayunitnumber(__)~659566.md) — Returns the logical unit number of a display.
- [`CGDisplayUsesOpenGLAcceleration(_:)`](cgdisplayusesopenglacceleration(__)~5d88af.md) — Returns a Boolean value indicating whether Quartz is using OpenGL-based window acceleration (Quartz Extreme) to render in a display.
- [`CGDisplayVendorNumber(_:)`](cgdisplayvendornumber(__)~a0971b.md) — Returns the vendor number of the specified display’s monitor.

### Registering for Notification of Display Configuration Changes

- [`CGDisplayRegisterReconfigurationCallback(_:_:)`](cgdisplayregisterreconfigurationcallback(____)~56ad61.md) — Registers a callback function to be invoked whenever a local display is reconfigured.
- [`CGDisplayRemoveReconfigurationCallback(_:_:)`](cgdisplayremovereconfigurationcallback(____)~cd9204.md) — Removes the registration of a callback function that’s invoked whenever a local display is reconfigured.

### Retrieving Display Parameters

- [`CGDisplayBounds(_:)`](cgdisplaybounds(__)~52089e.md) — Returns the bounds of a display in the global display coordinate space.
- [`CGDisplayPixelsHigh(_:)`](cgdisplaypixelshigh(__)~15bbc2.md) — Returns the display height in pixel units.
- [`CGDisplayPixelsWide(_:)`](cgdisplaypixelswide(__)~b97d9e.md) — Returns the display width in pixel units.

### Creating and Managing Display Modes

- [`CGDisplayAvailableModes(_:)`](cgdisplayavailablemodes(__)~d2214c.md) — Returns information about the currently available display modes. *(deprecated)*
- [`CGDisplayBestModeForParameters(_:_:_:_:_:)`](cgdisplaybestmodeforparameters(__________)~c3ab3c.md) — Returns information about the display mode closest to a specified depth and screen size. *(deprecated)*
- [`CGDisplayBestModeForParametersAndRefreshRate(_:_:_:_:_:_:)`](cgdisplaybestmodeforparametersandrefreshrate(____________)~5c212a.md) — Returns information about the display mode closest to a specified depth, screen size, and refresh rate. *(deprecated)*
- [`CGDisplayCurrentMode(_:)`](cgdisplaycurrentmode(__)~1a4a08.md) — Returns information about the current display mode. *(deprecated)*
- [`CGDisplaySwitchToMode(_:_:)`](cgdisplayswitchtomode(____)~44d2c0.md) — Switches a display to a different mode. *(deprecated)*
- [`CGDisplayCopyDisplayMode(_:)`](cgdisplaycopydisplaymode(__)~5be258.md) — Returns information about a display’s current configuration.
- [`CGDisplayCopyAllDisplayModes(_:_:)`](cgdisplaycopyalldisplaymodes(____)~67de1a.md) — Returns information about the currently available display modes.
- [`CGDisplaySetDisplayMode(_:_:_:)`](cgdisplaysetdisplaymode(______)~eb41e6.md) — Switches a display to a different mode.

### Getting Information About a Display Mode

- [`width`](cgdisplaymode/width.md) — Returns the width of the specified display mode.
- [`height`](cgdisplaymode/height.md) — Returns the height of the specified display mode.
- [`pixelEncoding`](cgdisplaymode/pixelencoding.md) — Returns the pixel encoding of the specified display mode. *(deprecated)*
- [`refreshRate`](cgdisplaymode/refreshrate.md) — Returns the refresh rate of the specified display mode.
- [`ioFlags`](cgdisplaymode/ioflags.md) — Returns the I/O Kit flags of the specified display mode.
- [`ioDisplayModeID`](cgdisplaymode/iodisplaymodeid.md) — Returns the I/O Kit display mode ID of the specified display mode.
- [`isUsableForDesktopGUI()`](cgdisplaymode/isusablefordesktopgui().md) — Returns a Boolean value indicating whether the specified display mode is usable for a desktop graphical user interface.
- [`typeID`](cgdisplaymode/typeid.md) — Returns the type identifier of Quartz display modes.

### Adjusting the Display Gamma

- [`CGSetDisplayTransferByFormula(_:_:_:_:_:_:_:_:_:_:)`](cgsetdisplaytransferbyformula(____________________)~601efc.md) — Sets the gamma function for a display by specifying the coefficients of the gamma transfer formula.
- [`CGGetDisplayTransferByFormula(_:_:_:_:_:_:_:_:_:_:)`](cggetdisplaytransferbyformula(____________________)~446938.md) — Gets the coefficients of the gamma transfer formula for a display.
- [`CGSetDisplayTransferByTable(_:_:_:_:_:)`](cgsetdisplaytransferbytable(__________)~dbf181.md) — Sets the color gamma function for a display by specifying the values in the RGB gamma tables.
- [`CGGetDisplayTransferByTable(_:_:_:_:_:_:)`](cggetdisplaytransferbytable(____________)~71ae33.md) — Gets the values in the RGB gamma tables for a display.
- [`CGSetDisplayTransferByByteTable(_:_:_:_:_:)`](cgsetdisplaytransferbybytetable(__________)~d67f78.md) — Sets the byte values in the 8-bit RGB gamma tables for a display.
- [`CGDisplayRestoreColorSyncSettings()`](cgdisplayrestorecolorsyncsettings().md) — Restores the gamma tables to the values in the user’s ColorSync display profile.
- [`CGDisplayGammaTableCapacity(_:)`](cgdisplaygammatablecapacity(__)~b11693.md) — Returns the capacity, or number of entries, in the gamma table for a display.

### Display Fade Effects

- [`CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)`](cgconfiguredisplayfadeeffect(____________)~8706db.md) — Modifies the settings of the built-in fade effect that occurs during a display configuration.
- [`CGAcquireDisplayFadeReservation(_:_:)`](cgacquiredisplayfadereservation(____)~ba5fe3.md) — Reserves the fade hardware for a specified time interval.
- [`CGDisplayFade(_:_:_:_:_:_:_:_:)`](cgdisplayfade(________________)~c0eda8.md) — Performs a single fade operation.
- [`CGDisplayFadeOperationInProgress()`](cgdisplayfadeoperationinprogress().md) — Returns a Boolean value indicating whether a fade operation is currently in progress. *(deprecated)*
- [`CGReleaseDisplayFadeReservation(_:)`](cgreleasedisplayfadereservation(__)~de1ad2.md) — Releases a display fade reservation, and unfades the display if needed.

### Controlling the Mouse Cursor

- [`CGDisplayHideCursor(_:)`](cgdisplayhidecursor(__)~00ddb5.md) — Hides the mouse cursor, and increments the hide cursor count.
- [`CGDisplayShowCursor(_:)`](cgdisplayshowcursor(__)~b499f0.md) — Decrements the hide cursor count, and shows the mouse cursor if the count is `0`.
- [`CGDisplayMoveCursorToPoint(_:_:)`](cgdisplaymovecursortopoint(____)~7ba3e7.md) — Moves the mouse cursor to a specified point relative to the upper-left corner of the display.
- [`CGCursorIsVisible()`](cgcursorisvisible().md) — Returns a Boolean value indicating whether the mouse cursor is visible. *(deprecated)*
- [`CGCursorIsDrawnInFramebuffer()`](cgcursorisdrawninframebuffer().md) — Returns a Boolean value indicating whether the mouse cursor is drawn in framebuffer memory. *(deprecated)*
- [`CGAssociateMouseAndMouseCursorPosition(_:)`](cgassociatemouseandmousecursorposition(__)~1e47c5.md) — Connects or disconnects the mouse and cursor while an application is in the foreground.
- [`CGWarpMouseCursorPosition(_:)`](cgwarpmousecursorposition(__)~f491bb.md) — Moves the mouse cursor without generating events.
- [`CGGetLastMouseDelta()`](cggetlastmousedelta().md) — Reports the change in mouse position since the last mouse movement event received by the application.

### Getting Window Server Information

- [`CGSessionCopyCurrentDictionary()`](cgsessioncopycurrentdictionary().md) — Returns information about the caller’s window server session.
- [`CGWindowServerCFMachPort()`](cgwindowservercfmachport().md) — Returns a Core Foundation Mach port (CFMachPort) that corresponds to the macOS window server. *(deprecated)*
- [`CGWindowLevelForKey(_:)`](cgwindowlevelforkey(__)~736c6d.md) — Returns the window level that corresponds to one of the standard window types.

### Getting Information About Refresh and Move Operations

- [`CGRegisterScreenRefreshCallback(_:_:)`](cgregisterscreenrefreshcallback(____)~8f9f3f.md) — Registers a callback function to be invoked when local displays are refreshed or modified. *(deprecated)*
- [`CGUnregisterScreenRefreshCallback(_:_:)`](cgunregisterscreenrefreshcallback(____)~d959af.md) — Removes a previously registered callback function invoked when local displays are refreshed or modified. *(deprecated)*
- [`CGWaitForScreenRefreshRects(_:_:)`](cgwaitforscreenrefreshrects(____)~9e277d.md) — Waits for screen refresh operations. *(deprecated)*
- [`CGScreenRegisterMoveCallback(_:_:)`](cgscreenregistermovecallback(____)~ec1d85.md) — Registers a callback function to be invoked when an area of the display is moved. *(deprecated)*
- [`CGScreenUnregisterMoveCallback(_:_:)`](cgscreenunregistermovecallback(____)~d36528.md) — Removes a previously registered callback function invoked when an area of the display is moved. *(deprecated)*
- [`CGWaitForScreenUpdateRects(_:_:_:_:_:)`](cgwaitforscreenupdaterects(__________)~b8c02a.md) — Waits for screen update operations. *(deprecated)*
- [`CGReleaseScreenRefreshRects(_:)`](cgreleasescreenrefreshrects(__)~1609f3.md) — Deallocates a list of rectangles that represent changed areas on local displays. *(deprecated)*

### Callbacks

- [`CGDisplayReconfigurationCallBack`](cgdisplayreconfigurationcallback.md) — A client-supplied callback function that’s invoked whenever the configuration of a local display is changed.
- [`CGScreenRefreshCallback`](cgscreenrefreshcallback.md) — A client-supplied callback function that’s invoked when an area of the display is modified or refreshed.
- [`CGScreenUpdateMoveCallback`](cgscreenupdatemovecallback.md) — A client-supplied callback function invoked when an area of the display is moved.

### Data Types

- [`CGDirectDisplayID`](cgdirectdisplayid.md) — A unique identifier for an attached display.
- [`CGDisplayBlendFraction`](cgdisplayblendfraction.md) — The percentage of blend color used in a fade operation.
- [`CGDisplayConfigRef`](cgdisplayconfigref.md) — A reference to a display configuration transaction.
- [`CGDisplayCount`](cgdisplaycount.md) — The number of displays in various lists. *(deprecated)*
- [`CGDisplayErr`](cgdisplayerr.md) — A uniform type for result codes returned by functions in Quartz Display Services. *(deprecated)*
- [`CGDisplayFadeInterval`](cgdisplayfadeinterval.md) — The duration in seconds of a fade operation or a fade hardware reservation.
- [`CGDisplayFadeReservationToken`](cgdisplayfadereservationtoken.md) — A token issued by Quartz when reserving one or more displays for a fade operation during a specified interval.
- [`CGDisplayMode`](cgdisplaymode.md) — A reference to a display mode object.
- [`CGDisplayReservationInterval`](cgdisplayreservationinterval.md) — The time interval for a fade reservation.
- [`CGGammaValue`](cggammavalue.md) — A value used to map a color generated in software to a color supported by the display hardware.
- [`CGOpenGLDisplayMask`](cgopengldisplaymask.md) — A bitmask used in OpenGL to specify a set of attached displays.
- [`CGRectCount`](cgrectcount.md) — The size of an array of Quartz rectangles.
- [`CGRefreshRate`](cgrefreshrate.md) — A display’s refresh rate in frames per second.
- [`CGScreenUpdateMoveDelta`](cgscreenupdatemovedelta.md) — The distance, in pixel units, that an onscreen region moves.
- [`CGWindowLevel`](cgwindowlevel.md) — A level assigned to a window by an application framework.
- [`CGDisplayStream`](cgdisplaystream.md) — A reference to a display stream object.
- [`CGDisplayStreamUpdate`](cgdisplaystreamupdate.md) — A reference to frame update’s metadata.
- [`CGDisplayStreamFrameAvailableHandler`](cgdisplaystreamframeavailablehandler.md) — A block called when a data stream has a new frame event to process.

### Constants

- [`CGCaptureOptions`](cgcaptureoptions.md) — Configuration parameters that are used when capturing displays.
- [`CGDisplayChangeSummaryFlags`](cgdisplaychangesummaryflags.md) — The configuration parameters that are passed to a display reconfiguration callback function.
- [`CGConfigureOption`](cgconfigureoption.md) — The scope of the changes in a display configuration transaction.
- [Display Fade Blend Fractions](display-fade-blend-fractions.md) — The lower and upper bounds for blend color fractions during a display fade operation.
- [Display Fade Constants](display-fade-constants.md) — Values relating to fade operations.
- [Display ID Defaults](display-id-defaults.md) — Default values for a display ID.
- [Display Mode Standard Properties](display-mode-standard-properties.md) — Keys for the standard properties in a display mode dictionary.
- [Display Mode Optional Properties](display-mode-optional-properties.md) — Keys for optional properties in a display mode dictionary.
- [Reserved Window Levels](reserved-window-levels.md) — Window level constants.
- [`CGScreenUpdateOperation`](cgscreenupdateoperation.md) — Types of screen-update operations.
- [`CGWindowLevelKey`](cgwindowlevelkey.md) — Keys that represent the standard window levels in macOS. Quartz includes these keys to support application frameworks like Cocoa. Applications do not need to use them directly.
- [Window Server Session Properties](window-server-session-properties.md) — The keys for the standard properties in a window server session dictionary.
- [`CGDisplayStreamUpdateRectType`](cgdisplaystreamupdaterecttype.md) — Use these constants to determine which rectangles your app is interested in.
- [`CGDisplayStreamFrameStatus`](cgdisplaystreamframestatus.md) — Describes a frame update event.
- [Display Stream Optional Property Keys](display-stream-optional-property-keys.md) — These keys are used to populate the `properties` dictionary used when creating a new display stream.
- [Display Stream YCbCr to RGB conversion Matrix Options](display-stream-ycbcr-to-rgb-conversion-matrix-options.md) — These strings are used to specify a matrix for the `CGDisplayStream/yCbCrMatrix` option.

## See Also

### Related Documentation

- [Quartz Display Services Programming Topics](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/QuartzDisplayServicesConceptual/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004316)

### Services

- [Quartz Event Services](quartz-event-services.md) — Provides features for managing *event taps*—filters for observing and altering the stream of low-level user input events in macOS.
- [Quartz Window Services](quartz-window-services.md) — Provides information about the windows managed by the macOS window server.

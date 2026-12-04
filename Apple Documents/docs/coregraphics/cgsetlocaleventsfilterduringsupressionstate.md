---
title: "CGSetLocalEventsFilterDuringSupressionState"
path: /documentation/coregraphics/cgsetlocaleventsfilterduringsupressionstate
url: https://developer.apple.com/documentation/coregraphics/cgsetlocaleventsfilterduringsupressionstate
kind: macro
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGSetLocalEventsFilterDuringSupressionState

*Macro*

**Availability:** Mac Catalyst, macOS

```occ
#define CGSetLocalEventsFilterDuringSupressionState(filter, state)
```

## See Also

### Deprecated Functions

- [`CGPostKeyboardEvent(_:_:_:)`](cgpostkeyboardevent(______)~370f51.md) — Synthesizes a low-level keyboard event on the local machine. *(deprecated)*
- [`CGPostMouseEvent`](cgpostmouseevent.md) — Synthesizes a low-level mouse-button event on the local machine. *(deprecated)*
- [`CGPostScrollWheelEvent`](cgpostscrollwheelevent.md) — Synthesizes a low-level scrolling event on the local machine. *(deprecated)*
- [`CGEnableEventStateCombining(_:)`](cgenableeventstatecombining(__)~3ef383.md) — Enables or disables the merging of actual key and mouse state with the application-specified state in a synthetic event. *(deprecated)*
- [`CGInhibitLocalEvents(_:)`](cginhibitlocalevents(__)~3b151e.md) — Turns off local hardware events in the current session. *(deprecated)*
- [`CGSetLocalEventsFilterDuringSuppressionState(_:_:)`](cgsetlocaleventsfilterduringsuppressionstate(____)~5bdaeb.md) — Filters local hardware events from the keyboard and mouse during the short interval after a synthetic event is posted. *(deprecated)*
- [`CGSetLocalEventsSuppressionInterval(_:)`](cgsetlocaleventssuppressioninterval(__)~522fbd.md) — Sets the time interval in seconds that local hardware events are suppressed after posting a synthetic event. *(deprecated)*

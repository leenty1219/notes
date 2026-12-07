---
title: "contextualActionsInfoView"
path: /documentation/avkit/avplayerviewcontroller/contextualactionsinfoview
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/contextualactionsinfoview
kind: property
module: AVKit
platforms: "visionOS 1.0+"
---

# contextualActionsInfoView

*Instance Property*

A view the system shows adjacent to the contextual actions that’s suitable for showing related information.

**Availability:** visionOS 1.0+

```swift
var contextualActionsInfoView: UIView { get }
```

## Discussion

Use this view to add additional metadata, information, and artwork as subviews.

## See Also

### Configuring the visionOS player UI

- [`infoViewActions`](infoviewactions.md) — An array of actions to present in the Info content view.
- [`customInfoViewControllers`](custominfoviewcontrollers.md) — An array of view controllers to display as content tabs in the player user interface.
- [`contextualActions`](contextualactions.md) — An array of action controls to present contextually during playback.
- [`contextualActionsPreviewImage`](contextualactionspreviewimage.md) — An image to show alongside the contextual actions.
- [`requiresMonoscopicViewingMode`](requiresmonoscopicviewingmode.md) — A Boolean value that indicates whether to permit playback of 2D video content only.
- [`experienceController`](experiencecontroller.md) — The experience controller for this view controller.
- [`groupExperienceCoordinator`](groupexperiencecoordinator.md) — The group experience coordinator for this view controller.
- [`viewport`](viewport.md) — A configuration object that manages viewport settings for different presentation modes.
- [`AVViewport`](../avviewport.md) — An object that provides configuration options for how the player displays content in different viewing contexts.

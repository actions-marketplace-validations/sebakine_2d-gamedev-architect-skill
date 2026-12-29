# /qa — measure, reproduce, tune

Write `docs/QA.md` with build ID, device, browser, seed, inputs, expected/actual, severity and evidence path. Distinguish pass, fail and untested. Reproduce on the exported build. Keep one variable per tuning experiment.

## Balance

Save `data/balance.csv`. For positive damage and interval, damage=max(1,raw−armor), hits=ceil(hp/damage), time to kill=(hits−1)×interval assuming an immediate guaranteed first hit. Net coins/run=reward−cost. Runs to buy from zero=ceil(price/net) for positive net, otherwise unreachable for positive price. Flag impossible purchases and one-shot outliers.

```csv
enemy,hp,raw,armor,interval_s,hits,ttk_s,reward,cost,price,runs
mite,20,8,2,0.5,4,1.5,10,2,40,5
guard,48,10,2,0.6,6,3.0,15,5,40,4
```

Compare predicted TTK with median observed over 20 seeded fights. Model misses and travel separately. Check economy after losses, repeated rewards and retries.

## Web smoke test

Use browser test tooling (such as Playwright) for HTML5, WebGL and browser UI. Supply the served URL, start action, canvas selector, budgets and evidence destination. Without automation access save this as `tests/slice.spec.ts` and mark pending. Use a QA build only. Its adapter must set canvas data-ready="true" after the first playable draw, initialize data-frames and data-jumps to "0", increment frames after each actual rendered frame and jumps only on accepted jumps. Bridge exported engines through a web host adapter. Start grounded. Use a stable nonblank reference screenshot for visual regressions when available.

```typescript
import { expect, test, type Page } from "@playwright/test";

function observeErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error") errors.push(message.text());
  });
  return errors;
}

async function measureFps(canvas: HTMLCanvasElement): Promise<number> {
  const first = Number(canvas.dataset.frames);
  const start = Number(document.timeline.currentTime ?? 0);
  await new Promise<void>(resolve => setTimeout(resolve, 2000));
  return (Number(canvas.dataset.frames) - first) * 1000 / (Number(document.timeline.currentTime ?? 0) - start);
}

test("playable slice", async ({ page }, info) => {
  const errors = observeErrors(page);
  await page.goto("/", {
    waitUntil: "domcontentloaded"
  });
  const canvas = page.locator("canvas").first();
  await expect(canvas).toBeVisible();
  await expect(canvas).toHaveAttribute("data-ready", "true");
  const loadMs = await page.evaluate(() => Number(document.timeline.currentTime ?? 0));
  expect(loadMs).toBeLessThan(5000);
  await canvas.focus();
  await expect(canvas).toHaveAttribute("data-jumps", "0");
  await page.keyboard.down("Space");
  await page.keyboard.up("Space");
  await expect(canvas).toHaveAttribute("data-jumps", "1");
  const fps = await canvas.evaluate(measureFps);
  await info.attach("frame", { body: await canvas.screenshot(), contentType: "image/png" });
  await info.attach("metrics", { body: JSON.stringify({ loadMs, fps, errors }), contentType: "application/json" });
  expect(errors).toEqual([]);
  expect(fps).toBeGreaterThanOrEqual(50);
});
```

The load sample includes automation delay. Set thresholds before testing on comparable hardware. Review the frame for blank output. Repeat five cold starts and report worst load and lowest sample. For mobile also test touch, background/resume and thermal throttling on physical devices.

## Domain regression

For the /arch Locomotion contract use Godot 4 with the GUT unit test runner. Save `test/unit/test_locomotion.gd` and run that directory in GUT.

```gdscript
extends GutTest

func test_apex_and_landing() -> void:
    var motion: Locomotion = create_locomotion()
    assert_eq(motion.resolve(false, -1.0), Locomotion.Mode.RISING)
    assert_eq(motion.resolve(false, 0.0), Locomotion.Mode.FALLING)
    assert_eq(motion.resolve(true, 0.0), Locomotion.Mode.GROUNDED)
```

For Unity Test Framework use an EditMode test assembly referencing the gameplay assembly. Run in Test Runner.

```csharp
using NUnit.Framework;

public sealed class LocomotionTests
{
    [Test]
    public void RepeatedFallPublishesOneChange()
    {
        var motion = new Locomotion();
        int changes = 0;
        motion.Changed += (previous, current) => changes++;
        motion.Resolve(false, 0f);
        Assert.AreEqual(Locomotion.Mode.Falling, motion.Resolve(false, 1f));
        Assert.AreEqual(1, changes);
    }
}
```

Block release on crashes, lost progress or broken slice paths. Record failing task in Blocker or route verified builds to /security.

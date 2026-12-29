# kaplay

Bind onUpdate and scene-local components. Use dt() for manual movement and avoid double-scaling move(). Cancel persistent subscriptions on scene exit.

Forbidden KAPLAY AI-slop patterns: never mix legacy kaboom package imports with kaplay. Never leave console.log() inside onUpdate(). Always unlock WebAudio on first user gesture and clear timers/tweens on restart.

Serve modules over HTTP. Exercise touch cancellation, audio unlock and restart. Record engine version, input map, units and export target in docs/ARCHITECTURE.md. Verify identical travel over one second at two render rates.

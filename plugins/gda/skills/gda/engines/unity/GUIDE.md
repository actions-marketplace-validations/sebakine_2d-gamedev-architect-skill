# unity

Bind Rigidbody2D in FixedUpdate and C# events. Capture input edges before physics. Detach listeners on disable. Use consistent sprite PPU.

Forbidden Unity AI-slop patterns: never mix legacy Input.GetAxis/GetKey with UnityEngine.InputSystem in the same project. Never call GameObject.Find(), FindObjectOfType<T>() or Debug.Log() inside Update()/FixedUpdate(). Always multiply non-physics Update() motion by Time.deltaTime.

Run EditMode rules then PlayMode reset. Check scene list and profile a device build. Record engine version, input map, units and export target in docs/ARCHITECTURE.md. Verify identical travel over one second at two render rates.

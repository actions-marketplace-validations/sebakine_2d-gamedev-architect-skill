using UnityEngine;

[RequireComponent(typeof(Rigidbody2D))]
public sealed class Pilot : MonoBehaviour
{
    private Rigidbody2D body;
    private Vector2 intent;

    private void Awake() => body = GetComponent<Rigidbody2D>();

    private void Update() => intent = Vector2.ClampMagnitude(
        new Vector2(Input.GetAxisRaw("Horizontal"), Input.GetAxisRaw("Vertical")), 1f);

    private void FixedUpdate() =>
        body.MovePosition(body.position + intent * (4f * Time.fixedDeltaTime));
}

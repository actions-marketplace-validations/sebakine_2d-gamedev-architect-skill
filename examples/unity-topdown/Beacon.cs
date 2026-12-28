using UnityEngine;
using System;

public sealed class Beacon : MonoBehaviour
{
    public event Action Collected = delegate { };

    private void OnTriggerEnter2D(Collider2D other)
    {
        if (!other.CompareTag("Player") || !gameObject.activeSelf) return;
        gameObject.SetActive(false);
        Collected();
    }
}

# -*- coding: utf-8 -*-
"""Ableton Live 12 Remote Script entry point for SL88 GT <-> Rust Bridge."""

from .bridge_surface import SL88BridgeSurface


def create_instance(c_instance):
    """Called by Ableton Live when instantiating this Control Surface."""
    return SL88BridgeSurface(c_instance)

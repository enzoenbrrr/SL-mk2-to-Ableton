# -*- coding: utf-8 -*-
"""Ableton Live 12 Remote Script entry point for SL mk2 <-> Rust Bridge."""

from .bridge_surface import SLmk2BridgeSurface


def create_instance(c_instance):
    """Called by Ableton Live when instantiating this Control Surface."""
    return SLmk2BridgeSurface(c_instance)

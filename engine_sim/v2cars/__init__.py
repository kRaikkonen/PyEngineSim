"""One file per car for the v2 voice: everything about that car the core is
told, from the real car, in one place.

A module here may define any of
    exhaust(eng) -> core_exhaust.Network      the exhaust (required)
    intake(eng)  -> core_exhaust.Network      the intake
    burn(eng, rpm, load) -> (ca50, burn_deg, ccv)
and must say in its docstring what is FROM THE CAR (with the source) and
what is ESTIMATED.  Where a module exists it takes precedence over the
functions in core_exhaust.py.
"""
import importlib

MODULES = {
    "6": "murcielago",
    "7": "f2004",
    "lfax": "lfa",
    "5": "lfa",
    "audiv8": "r8_42",
    "4": "f458",
    "aven": "aventador",
}


def module(key):
    """The car module of preset ``key``, or None."""
    name = MODULES.get(key)
    if not name:
        return None
    try:
        return importlib.import_module("engine_sim.v2cars." + name)
    except ModuleNotFoundError as exc:
        if exc.name == "engine_sim.v2cars." + name:
            return None
        raise

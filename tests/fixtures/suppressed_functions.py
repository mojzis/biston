"""Constructors that only store their dependencies, next to a real clone pair.

`Mailer.__init__` and `Billing.__init__` hash identically: each assigns five
parameters to attributes of the same shape. Under default config they are a
clone pair; with `[suppress] functions = ["__init__"]` both must drop out before
pairing and be counted as suppressed by config. `summarize_orders` and
`summarize_refunds` are a clone pair with other names, and must still be
reported: the key matches function names, not files.
"""


class Mailer:
    def __init__(self, transport, templates, clock, settings, audit):
        self.transport = transport
        self.templates = templates
        self.clock = clock
        self.settings = settings
        self.audit = audit


class Billing:
    def __init__(self, ledger, rates, clock, settings, events):
        self.ledger = ledger
        self.rates = rates
        self.clock = clock
        self.settings = settings
        self.events = events


def summarize_orders(items):
    result = []
    for item in items:
        value = item * 2
        if value > 10:
            result.append(value)
        else:
            result.append(0)
    total = sum(result)
    average = total / len(result) if result else 0
    return {"result": result, "total": total, "average": average}


def summarize_refunds(items):
    result = []
    for item in items:
        value = item * 2
        if value > 10:
            result.append(value)
        else:
            result.append(0)
    total = sum(result)
    average = total / len(result) if result else 0
    return {"result": result, "total": total, "average": average}

"""Constructors that only store their dependencies, next to constructors with logic.

`Mailer.__init__` and `Billing.__init__` normalize to the same tree: each stores
five values on `self` and does nothing else. Every constructor of that length
would pair with them at 1.0, so a body of nothing but plain stores (a bare name,
a literal or an empty container on the right) must not be reported.

`Catalog.__init__` and `Inventory.__init__` store their arguments too, but then
build an index from them. That is logic, and the pair must still be reported:
the filter looks at what the body does, not at the function's name.
"""


class Mailer:
    def __init__(self, transport, templates, clock, settings, audit):
        self.transport = transport
        self.templates = templates
        self.clock: Clock = clock
        self.settings = settings
        self.audit = audit
        self.sent = []


class Billing:
    def __init__(self, ledger, rates, clock, settings, events):
        self.ledger = ledger
        self.rates = rates
        self.clock: Clock = clock
        self.settings = settings
        self.events = events
        self.pending = []


class Catalog:
    def __init__(self, rows, key):
        self.rows = rows
        self.index = {}
        for row in rows:
            value = row[key]
            if value in self.index:
                self.index[value].append(row)
            else:
                self.index[value] = [row]
        self.size = len(self.index)


class Inventory:
    def __init__(self, items, field):
        self.items = items
        self.index = {}
        for item in items:
            value = item[field]
            if value in self.index:
                self.index[value].append(item)
            else:
                self.index[value] = [item]
        self.size = len(self.index)

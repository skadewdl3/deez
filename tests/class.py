from deez import jit


class ContextManager:
    def __init__(self):
        self.resource = "Bruh"

    def __enter__(self):
        return self.resource

    def __exit__(self, exc_type, exc_value, traceback):
        self.resource = None


@jit
def test():
    with ContextManager() as resource:
        print(resource)


jit()

import * as React from "react"

import { cn } from "@/lib/utils"

/** The look of everything that is filled in or chosen from, in a form. */
const fieldClass =
  "min-h-12.5 w-full min-w-0 rounded-md border border-field-border bg-input px-3.5 text-base text-foreground hover:border-foreground disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-destructive"

function Input({ className, type, ...props }: React.ComponentProps<"input">) {
  return (
    <input
      type={type}
      data-slot="input"
      className={cn(
        "flex py-1 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground",
        fieldClass,
        className
      )}
      {...props}
    />
  )
}

export { Input, fieldClass }

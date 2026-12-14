//go:build mage

package main

import "os/exec"
import "os"

func run(target string) error {
	cmd := exec.Command("make", target)
	cmd.Stdout, cmd.Stderr, cmd.Stdin = os.Stdout, os.Stderr, os.Stdin
	return cmd.Run()
}

// Migrate applies all outstanding database migrations.
func Migrate() error { return run("migrate") }

// Dev starts the Docker development stack with hot reload.
func Dev() error { return run("dev-up") }

// Check runs all lint and unit/integration checks.
func Check() error { return run("check") }

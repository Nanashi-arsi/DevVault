import "./styles.css";

// Phase 0: navigation shell only. Views are not implemented yet.
const navItems = document.querySelectorAll<HTMLAnchorElement>(".nav-item");

navItems.forEach((item) => {
  item.addEventListener("click", (event) => {
    event.preventDefault();
    navItems.forEach((other) => other.classList.remove("active"));
    item.classList.add("active");
  });
});

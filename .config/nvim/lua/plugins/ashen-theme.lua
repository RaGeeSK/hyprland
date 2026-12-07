-- Ashen colorscheme (https://github.com/ficd0/ashen.nvim)
-- Фон оставлен текущим: #0e1116
return {
  {
    "ficd0/ashen.nvim",
    lazy = false,
    priority = 1000,
    opts = {
      colors = {
        background = "#0e1116",
      },
    },
    config = function(_, opts)
      require("ashen").setup(opts)
      vim.cmd.colorscheme("ashen")
    end,
  },
  {
    -- Говорим LazyVim использовать Ashen
    "LazyVim/LazyVim",
    opts = {
      colorscheme = "ashen",
    },
  },
}
